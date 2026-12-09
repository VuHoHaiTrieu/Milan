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
import java.util.ArrayDeque
import java.util.HashSet

class MainActivity : TauriActivity() {
  @Volatile private var pendingTreeUri: String? = null
  @Volatile private var cancelStorageScan = false

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }

  @Keep
  fun requestMilanTreePicker() {
    pendingTreeUri = null
    val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
      addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
      addFlags(Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
      addFlags(Intent.FLAG_GRANT_PREFIX_URI_PERMISSION)
    }
    startActivityForResult(intent, REQUEST_TREE_PICKER)
  }

  @Keep
  fun takeMilanTreePickerResult(): String? {
    val result = pendingTreeUri
    pendingTreeUri = null
    return result
  }

  @Keep
  fun cancelMilanStorageScan() {
    cancelStorageScan = true
  }

  @Keep
  fun scanMilanTree(uriText: String, topN: Int): String {
    cancelStorageScan = false
    val result = JSONObject()
    val progress = JSONObject().apply {
      put("filesProcessed", 0L)
      put("directoriesProcessed", 0L)
      put("bytesKnown", 0L)
      put("inaccessibleEntries", 0L)
      put("unknownSizeEntries", 0L)
      put("isIndeterminate", true)
    }
    val files = JSONArray()
    val directories = JSONArray()
    val errors = JSONArray()
    var filesProcessed = 0L
    var directoriesProcessed = 0L
    var bytesKnown = 0L
    var inaccessible = 0L
    var unknownSize = 0L
    var cancelled = false
    val seenDocumentIds = HashSet<String>()
    val pending = ArrayDeque<Pair<String, String>>()

    try {
      val treeUri = Uri.parse(uriText)
      val permission = contentResolver.persistedUriPermissions.firstOrNull { it.uri == treeUri && it.isReadPermission }
      if (permission == null) throw SecurityException("read permission for the selected folder is unavailable")
      val rootId = DocumentsContract.getTreeDocumentId(treeUri)
      pending.add(rootId to "")
      while (pending.isNotEmpty() && !cancelStorageScan) {
        val (parentId, parentPath) = pending.removeLast()
        directoriesProcessed++
        val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, parentId)
        try {
          contentResolver.query(
            childrenUri,
            arrayOf(
              DocumentsContract.Document.COLUMN_DOCUMENT_ID,
              DocumentsContract.Document.COLUMN_DISPLAY_NAME,
              DocumentsContract.Document.COLUMN_MIME_TYPE,
              DocumentsContract.Document.COLUMN_SIZE
            ),
            null,
            null,
            null
          )?.use { cursor ->
            val idIndex = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_DOCUMENT_ID)
            val nameIndex = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
            val mimeIndex = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_MIME_TYPE)
            val sizeIndex = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_SIZE)
            while (cursor.moveToNext() && !cancelStorageScan) {
              val documentId = if (idIndex >= 0) cursor.getString(idIndex) else null
              val name = if (nameIndex >= 0) cursor.getString(nameIndex) ?: "Unnamed" else "Unnamed"
              if (documentId.isNullOrBlank() || !seenDocumentIds.add(documentId)) {
                if (!documentId.isNullOrBlank()) addError(errors, "duplicate or invalid document id")
                continue
              }
              val relative = if (parentPath.isBlank()) name else "$parentPath/$name"
              val mime = if (mimeIndex >= 0) cursor.getString(mimeIndex) else null
              if (mime == DocumentsContract.Document.MIME_TYPE_DIR) {
                directories.put(JSONObject().apply { put("relativePath", relative); put("isDirectory", true); put("sizeBytes", JSONObject.NULL) })
                pending.add(documentId to relative)
              } else {
                filesProcessed++
                val size = if (sizeIndex >= 0 && !cursor.isNull(sizeIndex)) cursor.getLong(sizeIndex) else -1L
                val knownSize = if (size >= 0) size else null
                if (knownSize == null) unknownSize++ else bytesKnown = bytesKnown.saturatingAdd(knownSize)
                files.put(JSONObject().apply { put("relativePath", relative); put("isDirectory", false); put("sizeBytes", knownSize ?: JSONObject.NULL) })
              }
            }
          } ?: run { inaccessible++; addError(errors, "document provider returned no cursor") }
        } catch (error: Exception) {
          inaccessible++
          addError(errors, "$parentPath: ${error.javaClass.simpleName}")
        }
      }
      cancelled = cancelStorageScan
    } catch (error: Exception) {
      addError(errors, error.message ?: "Storage Access Framework provider error")
    }
    progress.put("filesProcessed", filesProcessed)
    progress.put("directoriesProcessed", directoriesProcessed)
    progress.put("bytesKnown", bytesKnown)
    progress.put("inaccessibleEntries", inaccessible)
    progress.put("unknownSizeEntries", unknownSize)
    result.put("progress", progress)
    result.put("largestFiles", limitLargest(files, topN))
    result.put("largestDirectories", limitEntries(directories, topN))
    result.put("errors", errors)
    result.put("partial", cancelled || inaccessible > 0 || unknownSize > 0)
    result.put("cancelled", cancelled)
    return result.toString()
  }

  private fun addError(errors: JSONArray, message: String) { if (errors.length() < MAX_ERRORS) errors.put(message.take(512)) }
  private fun limitEntries(entries: JSONArray, topN: Int): JSONArray { val result = JSONArray(); for (index in 0 until minOf(entries.length(), topN.coerceIn(1, MAX_TOP_N))) result.put(entries.get(index)); return result }
  private fun limitLargest(entries: JSONArray, topN: Int): JSONArray {
    val values = (0 until entries.length()).map { entries.getJSONObject(it) }.sortedByDescending { if (it.isNull("sizeBytes")) 0L else it.optLong("sizeBytes", 0L) }
    val result = JSONArray(); values.take(topN.coerceIn(1, MAX_TOP_N)).forEach { result.put(it) }; return result
  }
  private fun Long.saturatingAdd(value: Long): Long = if (Long.MAX_VALUE - this < value) Long.MAX_VALUE else this + value

  override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
    super.onActivityResult(requestCode, resultCode, data)
    if (requestCode != REQUEST_TREE_PICKER || resultCode != Activity.RESULT_OK) return
    val uri = data?.data ?: return
    try { contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION) } catch (_: SecurityException) { pendingTreeUri = null; return }
    pendingTreeUri = uri.toString()
  }

  companion object { private const val REQUEST_TREE_PICKER = 4101; private const val MAX_ERRORS = 200; private const val MAX_TOP_N = 100 }
}
