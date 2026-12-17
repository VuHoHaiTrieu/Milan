package com.vuhohaitrieu.milan

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Intent
import android.content.pm.PackageManager
import android.media.AudioManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.DocumentsContract
import android.provider.Settings
import androidx.annotation.Keep
import androidx.activity.enableEdgeToEdge
import org.json.JSONArray
import org.json.JSONObject
import java.security.MessageDigest
import java.util.concurrent.atomic.AtomicBoolean

class MainActivity : TauriActivity() {
  private val picker = SafPickerState()
  private val jobs = SafJobs()

  @Keep
  fun milanReadMediaVolume(): IntArray {
    val unavailable = intArrayOf(-1, -1, -1, -1, -1)
    val audio = getSystemService(AudioManager::class.java) ?: return unavailable
    val stream = AudioManager.STREAM_MUSIC
    return try {
      val minimum = if (Build.VERSION.SDK_INT >= 28) audio.getStreamMinVolume(stream) else -1
      intArrayOf(audio.getStreamVolume(stream), audio.getStreamMaxVolume(stream), minimum,
        if (audio.isStreamMute(stream)) 1 else 0, if (audio.isVolumeFixed) 1 else 0)
    } catch (_: SecurityException) {
      unavailable
    }
  }

  private data class NativeDestination(val intent: Intent, val identity: String)

  @Suppress("DEPRECATION")
  private fun nativeDestination(code: String): NativeDestination? {
    val appPackage = when (code) {
      "chrome" -> "com.android.chrome"
      "calculator" -> "com.google.android.calculator"
      else -> null
    }
    val intent: Intent
    val component: ComponentName
    if (appPackage != null) {
      intent = packageManager.getLaunchIntentForPackage(appPackage) ?: return null
      component = intent.component?.takeIf { it.packageName == appPackage } ?: return null
    } else {
      val action = when (code) {
        "wifi" -> Settings.ACTION_WIFI_SETTINGS
        "bluetooth" -> Settings.ACTION_BLUETOOTH_SETTINGS
        "battery" -> Settings.ACTION_BATTERY_SAVER_SETTINGS
        "storage" -> Settings.ACTION_INTERNAL_STORAGE_SETTINGS
        "display" -> Settings.ACTION_DISPLAY_SETTINGS
        "milanAppDetails" -> Settings.ACTION_APPLICATION_DETAILS_SETTINGS
        "network" -> Settings.ACTION_WIRELESS_SETTINGS
        else -> return null
      }
      intent = Intent(action)
      if (code == "milanAppDetails") {
        intent.data = Uri.fromParts("package", packageName, null)
      }
      val candidates = packageManager.queryIntentActivities(
        intent, PackageManager.MATCH_SYSTEM_ONLY or PackageManager.MATCH_DEFAULT_ONLY
      )
      val systemPage = candidates.singleOrNull()?.activityInfo ?: return null
      component = ComponentName(systemPage.packageName, systemPage.name)
    }
    val activity = packageManager.getActivityInfo(component, 0)
    if (!activity.exported || !activity.enabled || !activity.applicationInfo.enabled) return null
    val signingFlag = if (Build.VERSION.SDK_INT >= 28) {
      PackageManager.GET_SIGNING_CERTIFICATES
    } else {
      PackageManager.GET_SIGNATURES
    }
    val installed = packageManager.getPackageInfo(component.packageName, signingFlag)
    val signers = if (Build.VERSION.SDK_INT >= 28) {
      installed.signingInfo?.apkContentsSigners
    } else {
      installed.signatures
    }
    if (signers.isNullOrEmpty()) return null
    val signerDigests = signers.map { signature ->
      val digest = MessageDigest.getInstance("SHA-256").digest(signature.toByteArray())
      android.util.Base64.encodeToString(digest, android.util.Base64.NO_WRAP)
    }.sorted().joinToString(",")
    val identity = "${component.flattenToString()}|${installed.firstInstallTime}|${installed.lastUpdateTime}|$signerDigests"
    return NativeDestination(intent.setComponent(component), identity)
  }

  @Keep private fun resolveMilanNativeTarget(code: String): String? = try {
    nativeDestination(code)?.identity
  } catch (_: PackageManager.NameNotFoundException) {
    null
  } catch (_: SecurityException) {
    null
  }

  // JNI only. The Rust adapter has no registered activation command while gated.
  @Keep private fun dispatchMilanNativeTarget(code: String, identity: String): Boolean = try {
    val target = nativeDestination(code)
    if (target == null || target.identity != identity || isFinishing || isDestroyed) {
      false
    } else {
      startActivity(target.intent)
      true
    }
  } catch (_: PackageManager.NameNotFoundException) {
    false
  } catch (_: ActivityNotFoundException) {
    false
  } catch (_: SecurityException) {
    false
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    // Restore only an already granted READ capability. No scan starts automatically.
    contentResolver.persistedUriPermissions.firstOrNull { it.isReadPermission && !it.isWritePermission }
      ?.let { picker.finish("selected", it.uri.toString()) }
  }

  @Keep fun requestMilanTreePicker() {
    if (!picker.begin()) return
    try {
      val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION or Intent.FLAG_GRANT_PREFIX_URI_PERMISSION)
        putExtra(Intent.EXTRA_LOCAL_ONLY, true)
      }
      startActivityForResult(intent, REQUEST_TREE_PICKER)
    } catch (_: Exception) { picker.finish("error") }
  }
  @Keep fun takeMilanTreePickerResult(): String {
    val (status, uri) = picker.take()
    return JSONObject().put("status", status).put("uri", uri ?: JSONObject.NULL).toString()
  }
  @Keep fun prepareMilanStorageScan(id: String) { jobs.prepare(id) }
  @Keep fun cancelMilanStorageScan(id: String) { jobs.cancel(id) }
  @Keep fun releaseMilanStorageScan(id: String) { jobs.remove(id) }
  @Keep fun getMilanStorageProgress(id: String): String? = jobs.get(id)?.let { progressJson(it.progress.get()).toString() }

  /** Uses the normal PackageManager visibility rules; no QUERY_ALL_PACKAGES permission is requested. */
  @Keep fun getMilanApplicationReport(): String {
    val applications = JSONArray()
    var inaccessible = 0
    val installed = try { packageManager.getInstalledApplications(0) } catch (_: SecurityException) { emptyList() }
    installed.forEach { info ->
      try {
        val packageInfo = packageManager.getPackageInfo(info.packageName, 0)
        val label = packageManager.getApplicationLabel(info).toString().takeIf { it.isNotBlank() }
        applications.put(JSONObject()
          .put("identity", info.packageName)
          .put("name", label ?: JSONObject.NULL)
          .put("version", packageInfo.versionName ?: JSONObject.NULL)
          .put("installedSizeBytes", JSONObject.NULL))
      } catch (_: Exception) { inaccessible++ }
    }
    // Android 11+ package visibility limits inventory without broad declarations.
    val partial = true
    return JSONObject()
      .put("collectedAtMs", System.currentTimeMillis())
      .put("status", if (partial) "partiallySupported" else "available")
      .put("applications", applications)
      .put("observedCount", installed.size)
      .put("returnedCount", applications.length())
      .put("inaccessibleCount", inaccessible)
      .put("truncated", false)
      .put("reason", if (partial) "Some packages were inaccessible; Android package visibility may limit coverage" else "Android package visibility rules apply")
      .toString()
  }

  private fun parseSafSearch(json: String): SafSearchQuery? {
    if (json == "null") return null
    val value = JSONObject(json)
    fun string(key: String) = if (value.isNull(key)) null else value.getString(key)
    fun number(key: String) = if (value.isNull(key)) null else value.getLong(key)
    val extensions = value.optJSONArray("categoryExtensions")?.let { list ->
      (0 until list.length()).map(list::getString).toSet()
    }
    val sort = when (value.getString("sort")) {
      "largest" -> SafSearchSort.LARGEST
      "recent" -> SafSearchSort.RECENT
      "name" -> SafSearchSort.NAME
      else -> error("invalid_search_sort")
    }
    return SafSearchQuery(string("nameContains"), string("extension"), extensions,
      number("minBytes"), number("maxBytes"), number("modifiedAfterMs"), number("modifiedBeforeMs"), sort)
  }

  private fun safFiles(files: List<SafFile>) = JSONArray(files.map { file ->
    JSONObject().put("relativePath", file.relativePath).put("isDirectory", false)
      .put("sizeBytes", file.sizeBytes ?: JSONObject.NULL)
      .put("modifiedAtMs", file.modifiedAtMs ?: JSONObject.NULL)
  })

  @Keep fun scanMilanTree(jobId: String, uriText: String, topN: Int, searchJson: String): String {
    val job = jobs.get(jobId) ?: throw IllegalStateException("invalid_job")
    try {
      val search = parseSafSearch(searchJson)
      val tree = Uri.parse(uriText)
      val provider = object : SafMetadataProvider {
        private fun verifyGrant() {
          if (uriText.length > 2048 || tree.scheme != "content" || !DocumentsContract.isTreeUri(tree) ||
            contentResolver.persistedUriPermissions.none { it.uri == tree && it.isReadPermission && !it.isWritePermission }) {
            throw SecurityException("permission_denied")
          }
        }
        override fun root(): String { verifyGrant(); return DocumentsContract.getTreeDocumentId(tree) }
        override fun children(id: String, cancelled: AtomicBoolean, emit: (SafEntry) -> Boolean) {
          verifyGrant()
          val uri = DocumentsContract.buildChildDocumentsUriUsingTree(tree, id)
          val standard = arrayOf(DocumentsContract.Document.COLUMN_DOCUMENT_ID, DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE, DocumentsContract.Document.COLUMN_SIZE)
          val columns = if (search == null) standard else standard + DocumentsContract.Document.COLUMN_LAST_MODIFIED
          val cursor = contentResolver.query(uri, columns, null, null, null) ?: throw IllegalStateException("provider_error")
          cursor.use {
            val idCol = it.getColumnIndexOrThrow(columns[0])
            val nameCol = it.getColumnIndexOrThrow(columns[1])
            val mimeCol = it.getColumnIndexOrThrow(columns[2])
            val sizeCol = it.getColumnIndex(columns[3])
            val modifiedCol = it.getColumnIndex(DocumentsContract.Document.COLUMN_LAST_MODIFIED)
            while (!cancelled.get() && it.moveToNext()) {
              if (it.isNull(mimeCol)) throw IllegalStateException("invalid_metadata")
              val size = if (sizeCol < 0 || it.isNull(sizeCol)) null else it.getLong(sizeCol)
              val modified = if (modifiedCol < 0 || it.isNull(modifiedCol)) null else it.getLong(modifiedCol)
              if (!emit(SafEntry(it.getString(idCol) ?: "", it.getString(nameCol) ?: "",
                  it.getString(mimeCol) == DocumentsContract.Document.MIME_TYPE_DIR, size, modified))) break
            }
          }
        }
      }
      val result = SafScanner(provider).scan(job, topN, search)
      val response = JSONObject().put("progress", progressJson(result.progress)).put("largestFiles", safFiles(result.files))
        .put("errors", JSONArray(result.errors.map { JSONObject().put("code", it.code).put("relativePath", it.relativePath ?: JSONObject.NULL) })).put("cancelled", result.cancelled)
        .put("failure", result.failure ?: JSONObject.NULL)
      result.search?.let { report ->
        response.put("search", JSONObject().put("entries", safFiles(report.entries))
          .put("matched", report.matched).put("unknownMetadata", report.unknownMetadata))
      }
      return response.toString()
    } finally { jobs.remove(jobId) }
  }

  private fun progressJson(p: SafProgress) = JSONObject().put("filesProcessed", p.filesProcessed)
    .put("directoriesProcessed", p.directoriesProcessed).put("bytesKnown", p.bytesKnown)
    .put("inaccessibleEntries", p.inaccessibleEntries).put("unknownSizeEntries", p.unknownSizeEntries)
    .put("isIndeterminate", true)

  override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
    super.onActivityResult(requestCode, resultCode, data)
    if (requestCode != REQUEST_TREE_PICKER) return
    if (resultCode != Activity.RESULT_OK) { picker.finish("cancelled"); return }
    val uri = data?.data
    if (uri == null || uri.toString().length > 2048 || !DocumentsContract.isTreeUri(uri)) { picker.finish("error"); return }
    try {
      val grants = contentResolver.persistedUriPermissions
      if (grants.any { it.uri == uri && it.isWritePermission } ||
        (grants.size >= 16 && grants.none { it.uri == uri })) {
        picker.finish("error"); return
      }
      contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
      picker.finish("selected", uri.toString())
    } catch (_: SecurityException) { picker.finish("error") }
  }
  companion object { private const val REQUEST_TREE_PICKER = 4101 }
}
