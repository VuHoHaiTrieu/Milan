use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;
use windows::{
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Media::Audio::{
            Endpoints::IAudioEndpointVolume, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator,
            eMultimedia, eRender,
        },
        System::Com::{
            CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree, STGM_READ,
            StructuredStorage::{PropVariantClear, PropVariantToString},
        },
    },
    core::GUID,
};

use super::AudioLevel;
use crate::desktop_com::Apartment;

const TRIAL_PERCENT: u8 = 20;

#[derive(Clone, Debug, Eq, PartialEq)]
struct State {
    endpoint: String,
    scalar: u32,
    muted: bool,
}

impl State {
    fn percent(&self) -> u8 {
        (f32::from_bits(self.scalar) * 100.0).round() as u8
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VolumeTrial {
    output: String,
    initial_percent: u8,
    initial_muted: bool,
    target_percent: u8,
    #[serde(skip)]
    baseline: State,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ResultCode {
    AlreadyAtTarget,
    Restored,
    Stopped,
    StateChanged,
    Unavailable,
    ChangeUnverified,
    RestoreSkipped,
    RestoreUnverified,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Outcome {
    pub result: ResultCode,
    pub initial_percent: u8,
    pub verified_percent: Option<u8>,
    pub restored_percent: Option<u8>,
}

fn default_device() -> windows::core::Result<IMMDevice> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER)?;
        enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia)
    }
}

fn volume(device: &IMMDevice) -> windows::core::Result<IAudioEndpointVolume> {
    unsafe { device.Activate(CLSCTX_INPROC_SERVER, None) }
}

fn sample(endpoint: &IAudioEndpointVolume) -> Option<(f32, bool)> {
    let value = unsafe { endpoint.GetMasterVolumeLevelScalar() }.ok()?;
    let muted = unsafe { endpoint.GetMute() }.ok()?.as_bool();
    (0.0..=1.0).contains(&value).then_some((value, muted))
}

fn identity(device: &IMMDevice) -> Option<String> {
    let id = unsafe { device.GetId() }.ok()?;
    let value = unsafe { id.to_string() }.ok();
    unsafe { CoTaskMemFree(Some(id.0.cast())) };
    value
}

fn label(device: &IMMDevice) -> Option<String> {
    let store = unsafe { device.OpenPropertyStore(STGM_READ) }.ok()?;
    let mut value = unsafe { store.GetValue(&PKEY_Device_FriendlyName) }.ok()?;
    let mut buffer = [0u16; 160];
    let converted = unsafe { PropVariantToString(&value, &mut buffer) }.ok();
    let _ = unsafe { PropVariantClear(&mut value) };
    converted?;
    let end = buffer.iter().position(|&unit| unit == 0)?;
    let name = String::from_utf16(&buffer[..end]).ok()?;
    (!name.trim().is_empty() && !name.chars().any(char::is_control)).then_some(name)
}

fn state(device: &IMMDevice, control: &IAudioEndpointVolume) -> Option<State> {
    let (scalar, muted) = sample(control)?;
    Some(State {
        endpoint: identity(device)?,
        scalar: scalar.to_bits(),
        muted,
    })
}

pub(super) fn read() -> Option<AudioLevel> {
    let _apartment = Apartment::enter().ok()?;
    let (scalar, muted) = sample(&volume(&default_device().ok()?).ok()?)?;
    Some(AudioLevel::DefaultOutput {
        percent: (scalar * 100.0).round() as u8,
        muted,
    })
}

pub(crate) fn prepare() -> Option<VolumeTrial> {
    let _apartment = Apartment::enter().ok()?;
    let device = default_device().ok()?;
    let baseline = state(&device, &volume(&device).ok()?)?;
    Some(VolumeTrial {
        output: label(&device)?,
        initial_percent: baseline.percent(),
        initial_muted: baseline.muted,
        target_percent: TRIAL_PERCENT,
        baseline,
    })
}

trait Endpoint {
    type Control;

    fn current(&mut self) -> Option<(State, Self::Control)>;
    fn set(&mut self, control: &Self::Control, scalar: f32) -> bool;
}

struct CoreAudio;

impl Endpoint for CoreAudio {
    type Control = IAudioEndpointVolume;

    fn current(&mut self) -> Option<(State, Self::Control)> {
        let device = default_device().ok()?;
        let control = volume(&device).ok()?;
        Some((state(&device, &control)?, control))
    }

    fn set(&mut self, control: &Self::Control, scalar: f32) -> bool {
        // Keep this explicit COM endpoint rather than selecting an output again during a write.
        const CONTEXT: GUID = GUID::from_u128(0xf1a09029_32b4_4dbc_949b_0a78f2cee998);
        unsafe { control.SetMasterVolumeLevelScalar(scalar, &CONTEXT) }.is_ok()
    }
}

fn run(device: &mut impl Endpoint, trial: &VolumeTrial, stopped: &AtomicBool) -> Outcome {
    let mut receipt = Outcome {
        result: ResultCode::Unavailable,
        initial_percent: trial.initial_percent,
        verified_percent: None,
        restored_percent: None,
    };
    let end = 'trial: {
        let Some((before, control)) = device.current() else {
            break 'trial ResultCode::Unavailable;
        };
        if before != trial.baseline {
            break 'trial ResultCode::StateChanged;
        }
        if stopped.load(Ordering::Acquire) {
            break 'trial ResultCode::Stopped;
        }
        if before.percent() == TRIAL_PERCENT {
            receipt.verified_percent = Some(TRIAL_PERCENT);
            break 'trial ResultCode::AlreadyAtTarget;
        }
        if !device.set(&control, f32::from(TRIAL_PERCENT) / 100.0) {
            break 'trial ResultCode::ChangeUnverified;
        }
        let Some((applied, _)) = device.current() else {
            break 'trial ResultCode::ChangeUnverified;
        };
        if applied.endpoint != before.endpoint
            || applied.muted != before.muted
            || applied.percent() != TRIAL_PERCENT
        {
            break 'trial ResultCode::ChangeUnverified;
        }
        receipt.verified_percent = Some(applied.percent());
        // Compensation belongs to the approved trial, even if Stop follows the first write.
        let Some((current, control)) = device.current() else {
            break 'trial ResultCode::RestoreSkipped;
        };
        if current != applied {
            break 'trial ResultCode::RestoreSkipped;
        }
        if !device.set(&control, f32::from_bits(before.scalar))
            || !device
                .current()
                .is_some_and(|(restored, _)| restored == before)
        {
            break 'trial ResultCode::RestoreUnverified;
        }
        receipt.restored_percent = Some(before.percent());
        ResultCode::Restored
    };
    receipt.result = end;
    receipt
}

pub(crate) fn execute(trial: &VolumeTrial, stopped: &AtomicBool) -> Outcome {
    let Ok(_apartment) = Apartment::enter() else {
        return Outcome {
            result: ResultCode::Unavailable,
            initial_percent: trial.initial_percent,
            verified_percent: None,
            restored_percent: None,
        };
    };
    run(&mut CoreAudio, trial, stopped)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    struct Fixture {
        samples: VecDeque<Option<State>>,
        writes: Vec<(String, f32)>,
    }

    impl Endpoint for Fixture {
        type Control = String;

        fn current(&mut self) -> Option<(State, Self::Control)> {
            self.samples.pop_front().flatten().map(|state| {
                let control = state.endpoint.clone();
                (state, control)
            })
        }

        fn set(&mut self, control: &String, scalar: f32) -> bool {
            self.writes.push((control.clone(), scalar));
            true
        }
    }

    fn sample(endpoint: &str, scalar: f32) -> State {
        State {
            endpoint: endpoint.into(),
            scalar: scalar.to_bits(),
            muted: false,
        }
    }

    fn trial(baseline: State) -> VolumeTrial {
        VolumeTrial {
            output: "Synthetic speaker".into(),
            initial_percent: baseline.percent(),
            initial_muted: baseline.muted,
            target_percent: TRIAL_PERCENT,
            baseline,
        }
    }

    #[test]
    fn writes_once_then_restores_only_the_confirmed_endpoint_and_exact_level() {
        let prior = sample("a", 0.12345);
        let changed = sample("a", 0.20);
        let mut fixture = Fixture {
            samples: [
                Some(prior.clone()),
                Some(changed.clone()),
                Some(changed),
                Some(prior.clone()),
            ]
            .into(),
            writes: vec![],
        };
        let receipt = run(&mut fixture, &trial(prior), &AtomicBool::new(false));
        assert_eq!(receipt.result, ResultCode::Restored);
        assert_eq!(fixture.writes, [("a".into(), 0.20), ("a".into(), 0.12345)]);
        assert_eq!(receipt.restored_percent, Some(12));
    }

    #[test]
    fn stops_before_writing_on_changed_state_and_skips_unsafe_restore() {
        let prior = sample("a", 0.40);
        for changed in [sample("b", 0.40), sample("a", 0.41)] {
            let mut fixture = Fixture {
                samples: [Some(changed)].into(),
                writes: vec![],
            };
            assert_eq!(
                run(&mut fixture, &trial(prior.clone()), &AtomicBool::new(false)).result,
                ResultCode::StateChanged
            );
            assert!(fixture.writes.is_empty());
        }
        let mut fixture = Fixture {
            samples: [
                Some(prior.clone()),
                Some(sample("a", 0.20)),
                Some(sample("a", 0.21)),
            ]
            .into(),
            writes: vec![],
        };
        assert_eq!(
            run(&mut fixture, &trial(prior.clone()), &AtomicBool::new(false)).result,
            ResultCode::RestoreSkipped
        );
        assert_eq!(fixture.writes.len(), 1);
        let mut fixture = Fixture {
            samples: [Some(prior.clone()), None].into(),
            writes: vec![],
        };
        assert_eq!(
            run(&mut fixture, &trial(prior.clone()), &AtomicBool::new(false)).result,
            ResultCode::ChangeUnverified
        );
        assert_eq!(fixture.writes.len(), 1);
        let mut fixture = Fixture {
            samples: [Some(prior.clone())].into(),
            writes: vec![],
        };
        assert_eq!(
            run(&mut fixture, &trial(prior), &AtomicBool::new(true)).result,
            ResultCode::Stopped
        );
        assert!(fixture.writes.is_empty());
    }
}
