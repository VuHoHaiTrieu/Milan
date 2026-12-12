package com.vuhohaitrieu.milan

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.provider.DocumentsContract
import androidx.annotation.Keep
import androidx.activity.enableEdgeToEdge
import org.json.JSONArray
import org.json.JSONObject
import java.util.concurrent.atomic.AtomicBoolean

class MainActivity : TauriActivity() {
  private val picker = SafPickerState()
  private val jobs = SafJobs()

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

  @Keep fun scanMilanTree(jobId: String, uriText: String, topN: Int): String {
    val job = jobs.get(jobId) ?: throw IllegalStateException("invalid_job")
    try {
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
          val columns = arrayOf(DocumentsContract.Document.COLUMN_DOCUMENT_ID, DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE, DocumentsContract.Document.COLUMN_SIZE)
          val cursor = contentResolver.query(uri, columns, null, null, null) ?: throw IllegalStateException("provider_error")
          cursor.use {
            val idCol = it.getColumnIndexOrThrow(columns[0])
            val nameCol = it.getColumnIndexOrThrow(columns[1])
            val mimeCol = it.getColumnIndexOrThrow(columns[2])
            val sizeCol = it.getColumnIndex(columns[3])
            while (!cancelled.get() && it.moveToNext()) {
              if (it.isNull(mimeCol)) throw IllegalStateException("invalid_metadata")
              val size = if (sizeCol < 0 || it.isNull(sizeCol)) null else it.getLong(sizeCol)
              if (!emit(SafEntry(it.getString(idCol) ?: "", it.getString(nameCol) ?: "",
                  it.getString(mimeCol) == DocumentsContract.Document.MIME_TYPE_DIR, size))) break
            }
          }
        }
      }
      val result = SafScanner(provider).scan(job, topN)
      val files = JSONArray()
      result.files.forEach { files.put(JSONObject().put("relativePath", it.relativePath).put("isDirectory", false).put("sizeBytes", it.sizeBytes ?: JSONObject.NULL)) }
      return JSONObject().put("progress", progressJson(result.progress)).put("largestFiles", files)
        .put("errors", JSONArray(result.errors.map { JSONObject().put("code", it.code).put("relativePath", it.relativePath ?: JSONObject.NULL) })).put("cancelled", result.cancelled)
        .put("failure", result.failure ?: JSONObject.NULL).toString()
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
