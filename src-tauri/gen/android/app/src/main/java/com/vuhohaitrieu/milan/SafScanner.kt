package com.vuhohaitrieu.milan

import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicReference
import java.util.Locale

/** Metadata seam only. A provider never exposes a stream or a mutation operation. */
interface SafMetadataProvider {
  fun root(): String
  fun children(id: String, cancelled: AtomicBoolean, emit: (SafEntry) -> Boolean)
}
data class SafEntry(val id: String, val name: String, val directory: Boolean, val size: Long?,
  val modifiedAtMs: Long? = null)
data class SafFile(val relativePath: String, val sizeBytes: Long?, val modifiedAtMs: Long? = null)
data class SafProgress(val filesProcessed: Long = 0, val directoriesProcessed: Long = 0,
  val bytesKnown: Long = 0, val inaccessibleEntries: Long = 0, val unknownSizeEntries: Long = 0)
data class SafIssue(val code: String, val relativePath: String? = null)
data class SafResult(val progress: SafProgress, val files: List<SafFile>, val errors: List<SafIssue>,
  val cancelled: Boolean, val failure: String?, val search: SafSearchReport? = null)
enum class SafSearchSort { LARGEST, RECENT, NAME }
data class SafSearchQuery(val nameContains: String? = null, val extension: String? = null,
  val categoryExtensions: Set<String>? = null, val minBytes: Long? = null, val maxBytes: Long? = null,
  val modifiedAfterMs: Long? = null, val modifiedBeforeMs: Long? = null,
  val sort: SafSearchSort = SafSearchSort.LARGEST)
data class SafSearchReport(val entries: List<SafFile>, val matched: Long, val unknownMetadata: Long)

private class SafSearch(private val query: SafSearchQuery) {
  private val retained = mutableListOf<SafFile>()
  private var matched = 0L
  private var unknown = 0L
  private val comparator = Comparator<SafFile> { left, right ->
    val order = when (query.sort) {
      SafSearchSort.LARGEST -> compareValues(right.sizeBytes, left.sizeBytes)
      SafSearchSort.RECENT -> compareValues(right.modifiedAtMs, left.modifiedAtMs)
      SafSearchSort.NAME -> 0
    }
    if (order != 0) order else left.relativePath.compareTo(right.relativePath)
  }

  fun observe(name: String, file: SafFile) {
    if (query.nameContains?.let { !name.lowercase(Locale.ROOT).contains(it) } == true) return
    val dot = name.lastIndexOf('.')
    val ext = if (dot > 0) name.substring(dot + 1).lowercase(Locale.ROOT) else null
    if (query.extension?.let { it != ext } == true ||
      query.categoryExtensions?.let { ext !in it } == true) return

    val size = file.sizeBytes
    val modified = file.modifiedAtMs
    if (size != null && outside(size, query.minBytes, query.maxBytes) ||
      modified != null && outside(modified, query.modifiedAfterMs, query.modifiedBeforeMs)) return
    if (size == null && (query.minBytes != null || query.maxBytes != null) ||
      modified == null && (query.modifiedAfterMs != null || query.modifiedBeforeMs != null)) {
      unknown++
      return
    }
    matched++
    val location = retained.binarySearch(file, comparator)
    val index = if (location < 0) -location - 1 else location
    if (index < 100) {
      retained.add(index, file)
      if (retained.size > 100) retained.removeAt(retained.lastIndex)
    }
  }

  private fun outside(value: Long, min: Long?, max: Long?) =
    (min != null && value < min) || (max != null && value > max)

  fun report() = SafSearchReport(retained.toList(), matched, unknown)
}
class SafJob {
  val cancelled = AtomicBoolean(false)
  val progress = AtomicReference(SafProgress())
}
class SafJobs {
  private val jobs = mutableMapOf<String, SafJob>()
  @Synchronized fun prepare(id: String) {
    require(id.length in 1..64 && !jobs.containsKey(id) && jobs.size < 2) { "job_quota" }
    jobs[id] = SafJob()
  }
  @Synchronized fun get(id: String): SafJob? = jobs[id]
  @Synchronized fun cancel(id: String) { jobs[id]?.cancelled?.set(true) }
  @Synchronized fun remove(id: String) { jobs.remove(id) }
}
class SafPickerState {
  private var state = "idle"
  private var uri: String? = null
  @Synchronized fun begin(): Boolean {
    if (state == "pending") return false
    state = "pending"; uri = null; return true
  }
  @Synchronized fun finish(outcome: String, selected: String? = null) { state = outcome; uri = selected }
  @Synchronized fun take(): Pair<String, String?> {
    val result = state to uri
    if (state != "pending") { state = "idle"; uri = null }
    return result
  }
}

class SafScanner(private val provider: SafMetadataProvider, private val now: () -> Long = System::nanoTime) {
  fun scan(job: SafJob, requestedTop: Int, query: SafSearchQuery? = null): SafResult {
    require(requestedTop in 1..100) { "invalid_top_n" }
    var p = SafProgress()
    val top = mutableListOf<SafFile>()
    val search = query?.let { SafSearch(it) }
    val errors = mutableListOf<SafIssue>()
    val pending = ArrayDeque<Pair<String, String>>()
    val seen = HashSet<String>()
    var failure: String? = null
    var limitReached = false
    var visited = 0
    var last = now()
    fun error(code: String, path: String? = null) {
      if (errors.size < 100) errors.add(SafIssue(code, path?.take(2048)))
      else errors[99] = SafIssue("errors_truncated")
    }
    fun publish(force: Boolean = false) {
      val time = now()
      if (force || time - last >= 100_000_000L) { job.progress.set(p); last = time }
    }
    try {
      if (!job.cancelled.get()) {
        val root = provider.root()
        require(root.isNotBlank() && root.length <= 2048) { "invalid_metadata" }
        seen.add(root); pending.add(root to "")
      }
      while (pending.isNotEmpty() && !job.cancelled.get() && !limitReached) {
        val (parent, prefix) = pending.removeLast()
        p = p.copy(directoriesProcessed = p.directoriesProcessed + 1)
        publish(p.directoriesProcessed == 1L)
        try {
          provider.children(parent, job.cancelled) { entry ->
            if (job.cancelled.get() || limitReached) return@children false
            if (seen.size >= 4096 || visited >= 100_000) { error("entry_quota"); limitReached = true; return@children false }
            visited++
            if (entry.id.isBlank() || entry.id.length > 2048 || entry.name.isBlank() ||
                entry.name == "." || entry.name == ".." || entry.name.any { it == '/' || it == '\\' || it.code < 32 } ||
                entry.name.length + prefix.length + 1 > 2048 || !seen.add(entry.id)) {
              p = p.copy(inaccessibleEntries = p.inaccessibleEntries + 1)
              error("invalid_metadata", prefix); publish(); return@children true
            }
            val relative = if (prefix.isEmpty()) entry.name else "$prefix/${entry.name}"
            if (entry.directory) {
              if (pending.size >= 256) { p = p.copy(inaccessibleEntries = p.inaccessibleEntries + 1); error("queue_quota", relative) }
              else pending.add(entry.id to relative)
            } else {
              val size = entry.size?.takeIf { it >= 0 }
              val total = if (size == null) p.bytesKnown else if (Long.MAX_VALUE - p.bytesKnown < size) {
                error("size_overflow"); Long.MAX_VALUE
              } else p.bytesKnown + size
              p = p.copy(filesProcessed = p.filesProcessed + 1, bytesKnown = total,
                unknownSizeEntries = p.unknownSizeEntries + if (size == null) 1 else 0)
              val item = SafFile(relative, size, entry.modifiedAtMs?.takeIf { it >= 0 })
              search?.observe(entry.name, item)
              val index = top.indexOfFirst { (it.sizeBytes ?: -1) < (size ?: -1) }.let { if (it < 0) top.size else it }
              if (index < requestedTop) { top.add(index, item); if (top.size > requestedTop) top.removeAt(top.lastIndex) }
            }
            publish(); true
          }
        } catch (_: SecurityException) {
          p = p.copy(inaccessibleEntries = p.inaccessibleEntries + 1)
          failure = "permission_denied"; error("permission_denied", prefix); break
        } catch (_: Exception) {
          p = p.copy(inaccessibleEntries = p.inaccessibleEntries + 1); error("provider_error", prefix)
          if (prefix.isEmpty() && p.filesProcessed == 0L) { failure = "provider_error"; break }
        }
      }
    } catch (_: SecurityException) {
      p = p.copy(inaccessibleEntries = p.inaccessibleEntries + 1); failure = "permission_denied"; error("permission_denied")
    } catch (_: Exception) {
      p = p.copy(inaccessibleEntries = p.inaccessibleEntries + 1); failure = "provider_error"; error("provider_error")
    }
    publish(true)
    return SafResult(p, top.toList(), errors.toList(), job.cancelled.get(), failure, search?.report())
  }
}
