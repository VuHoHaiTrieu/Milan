import { invoke } from "@tauri-apps/api/core";

export type MetricStatus = "available" | "unavailable" | "unsupported" | "error";

export interface Metric<T> {
  value: T | null;
  status: MetricStatus;
  reason: string | null;
}

export interface DeviceSnapshot {
  schemaVersion: number;
  collectedAtMs: number;
  operatingSystem: {
    name: Metric<string>;
    version: Metric<string>;
    architecture: Metric<string>;
  };
  cpu: {
    brand: Metric<string>;
    physicalCores: Metric<number>;
    logicalThreads: Metric<number>;
    usagePercent: Metric<number>;
  };
  memory: {
    totalBytes: Metric<number>;
    usedBytes: Metric<number>;
    availableBytes: Metric<number>;
  };
  gpu: {
    status: MetricStatus;
    adapters: Array<{ name: Metric<string>; dedicatedMemoryBytes: Metric<number>; usagePercent: Metric<number>; software: boolean }>;
    reason: string | null;
  };
  storage: Array<{
    name: Metric<string>;
    mountPoint: Metric<string>;
    totalBytes: Metric<number>;
    availableBytes: Metric<number>;
  }>;
  device: {
    manufacturer: Metric<string>;
    brand: Metric<string>;
    model: Metric<string>;
    androidVersion: Metric<string>;
    androidApiLevel: Metric<number>;
    supportedAbis: Metric<string[]>;
    cpuArchitecture: Metric<string>;
  };
  battery: {
    levelPercent: Metric<number>;
    chargingStatus: Metric<string>;
    chargingSource: Metric<string>;
    temperatureCelsius: Metric<number>;
    voltageMillivolts: Metric<number>;
  };
}

export function getSystemSnapshot(): Promise<DeviceSnapshot> {
  return invoke<DeviceSnapshot>("get_system_snapshot");
}
