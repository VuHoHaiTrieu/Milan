package com.vuhohaitrieu.milan

import org.junit.Assert.*
import org.junit.Test
import java.util.concurrent.atomic.AtomicBoolean

class SafScannerTest {
  private fun provider(block: (String, AtomicBoolean, (SafEntry) -> Boolean) -> Unit) = object : SafMetadataProvider {
    override fun root() = "root"
    override fun children(id: String, cancelled: AtomicBoolean, emit: (SafEntry) -> Boolean) = block(id, cancelled, emit)
  }
  @Test fun boundedTopAndEntryQuota() {
    val source = provider { _, _, emit -> for (i in 1..100_000) { if (!emit(SafEntry("id$i", "tệp-$i", false, i.toLong()))) break } }
    val result = SafScanner(source).scan(SafJob(), 20)
    assertEquals(20, result.files.size)
    assertEquals(4095L, result.progress.filesProcessed)
    assertEquals(4095L, result.files.first().sizeBytes)
    assertTrue(result.errors.any { it.code == "entry_quota" })
  }
  @Test fun searchVisitsNonTopEntriesAndKeepsUnknownDatesSeparate() {
    val source = provider { id, _, emit ->
      if (id == "root") {
        emit(SafEntry("large", "large.bin", false, 4096, 50))
        emit(SafEntry("folder", "nested", true, null))
      } else {
        emit(SafEntry("matched", "BÁO CÁO.PDF", false, 4, 20))
        emit(SafEntry("unknown", "báo cáo khác.pdf", false, 5))
        emit(SafEntry("wrong", "báo cáo.zip", false, 8, 20))
      }
    }
    val result = SafScanner(source).scan(SafJob(), 1, SafSearchQuery(nameContains = "báo cáo",
      categoryExtensions = setOf("pdf"), modifiedAfterMs = 20))
    assertEquals("large.bin", result.files.single().relativePath)
    val found = result.search!!
    assertEquals(listOf("nested/BÁO CÁO.PDF"), found.entries.map { it.relativePath })
    assertEquals(1L, found.matched)
    assertEquals(1L, found.unknownMetadata)
  }
  @Test fun searchKeepsBestHundredEvenWhenLaterEntriesRankHigher() {
    val source = provider { _, _, emit ->
      for (i in 1..135) emit(SafEntry("id$i", "file-$i", false, i.toLong(), i.toLong()))
    }
    val found = SafScanner(source).scan(SafJob(), 1, SafSearchQuery(sort = SafSearchSort.RECENT)).search!!
    assertEquals(135L, found.matched)
    assertEquals(100, found.entries.size)
    assertEquals(135L, found.entries.first().modifiedAtMs)
    assertEquals(36L, found.entries.last().modifiedAtMs)
  }
  @Test fun revokedPermissionIsFailureNotEmptySuccess() {
    val source = object : SafMetadataProvider {
      override fun root(): String = throw SecurityException()
      override fun children(id: String, cancelled: AtomicBoolean, emit: (SafEntry) -> Boolean) = Unit
    }
    val result = SafScanner(source).scan(SafJob(), 20)
    assertEquals("permission_denied", result.failure)
    assertEquals(1L, result.progress.inaccessibleEntries)
  }
  @Test fun independentCancellationBeforeStartAndQuotaRelease() {
    val jobs = SafJobs(); jobs.prepare("a"); jobs.prepare("b")
    try { jobs.prepare("c"); fail("expected quota") } catch (_: IllegalArgumentException) { }
    jobs.cancel("a"); val a = jobs.get("a")!!; val b = jobs.get("b")!!
    val scanner = SafScanner(provider { _, _, emit -> emit(SafEntry("file", "file", false, 2)) })
    assertTrue(scanner.scan(a, 2).cancelled); assertEquals(0, a.progress.get().filesProcessed.toInt())
    assertFalse(scanner.scan(b, 2).cancelled); assertEquals(1, b.progress.get().filesProcessed.toInt())
    jobs.remove("a"); jobs.prepare("c"); assertNull(jobs.get("a"))
  }
  @Test fun progressBeforeCompletionAndCancellationPreservePartialFiles() {
    val job = SafJob(); var clock = 0L
    val source = provider { _, _, emit ->
      emit(SafEntry("a", "a", false, 10)); assertEquals(1L, job.progress.get().filesProcessed)
      job.cancelled.set(true); assertFalse(emit(SafEntry("b", "b", false, 20)))
    }
    val result = SafScanner(source) { clock += 200_000_000L; clock }.scan(job, 20)
    assertTrue(result.cancelled); assertEquals(1, result.files.size)
  }
  @Test fun providerFailureAndUnknownSizeDifferFromEmpty() {
    val source = provider { id, _, emit ->
      if (id == "bad") throw IllegalStateException()
      emit(SafEntry("unknown", "日本語", false, null)); emit(SafEntry("bad", "blocked", true, null))
    }
    val result = SafScanner(source).scan(SafJob(), 20)
    assertNull(result.failure); assertEquals(1L, result.progress.unknownSizeEntries)
    assertEquals(1L, result.progress.inaccessibleEntries); assertEquals(listOf("provider_error"), result.errors.map { it.code })
    assertNull(result.files[0].sizeBytes)
    val empty = SafScanner(provider { _, _, _ -> }).scan(SafJob(), 20)
    assertTrue(empty.errors.isEmpty()); assertEquals(0L, empty.progress.filesProcessed)
  }
  @Test fun malformedMetadataAndErrorsAreBounded() {
    val source = provider { _, _, emit -> for (i in 0..999) { if (!emit(SafEntry("$i", "../escape", false, -1))) break } }
    val result = SafScanner(source).scan(SafJob(), 20)
    assertEquals(100, result.errors.size); assertEquals(1000L, result.progress.inaccessibleEntries)
    assertTrue(result.files.isEmpty())
  }
  @Test fun pendingQueueAndCyclesAreBounded() {
    val source = provider { id, _, emit -> if (id == "root") {
      emit(SafEntry("root", "cycle", true, null))
      for (i in 0..500) emit(SafEntry("dir$i", "d$i", true, null))
    } }
    val result = SafScanner(source).scan(SafJob(), 20)
    assertEquals(257L, result.progress.directoriesProcessed)
    assertTrue(result.errors.any { it.code == "queue_quota" }); assertTrue(result.errors.any { it.code == "invalid_metadata" })
  }
  @Test fun pickerDistinguishesCancelErrorAndSelectedWithoutReplay() {
    val picker = SafPickerState(); assertTrue(picker.begin()); assertFalse(picker.begin())
    picker.finish("cancelled"); assertEquals("cancelled", picker.take().first); assertEquals("idle", picker.take().first)
    picker.begin(); picker.finish("error"); assertEquals("error", picker.take().first)
    picker.begin(); picker.finish("selected", "opaque"); assertEquals("opaque", picker.take().second); assertNull(picker.take().second)
  }
  @Test fun revokedDuringScanPreservesAlreadyReadMetadata() {
    val result = SafScanner(provider { _, _, emit -> emit(SafEntry("a", "a", false, 1)); throw SecurityException() }).scan(SafJob(), 20)
    assertEquals("permission_denied", result.failure); assertEquals(1, result.files.size)
    assertEquals(1L, result.progress.inaccessibleEntries)
  }
  @Test fun negativeSizeAndOverlongPathAreNotFabricated() {
    val result = SafScanner(provider { _, _, emit ->
      emit(SafEntry("a", "unknown", false, -1)); emit(SafEntry("b", "x".repeat(2049), false, 123))
    }).scan(SafJob(), 20)
    assertEquals(1L, result.progress.unknownSizeEntries); assertEquals(0L, result.progress.bytesKnown)
    assertNull(result.files.single().sizeBytes); assertEquals(1L, result.progress.inaccessibleEntries)
  }
  @Test fun concurrentJobsDoNotCancelEachOther() {
    val jobs = SafJobs(); jobs.prepare("a"); jobs.prepare("b")
    val entered = java.util.concurrent.CountDownLatch(2)
    val release = java.util.concurrent.CountDownLatch(1)
    val results = java.util.concurrent.ConcurrentHashMap<String, SafResult>()
    val threads = listOf("a", "b").map { id -> Thread {
      results[id] = SafScanner(provider { _, _, emit ->
        entered.countDown(); check(release.await(5, java.util.concurrent.TimeUnit.SECONDS))
        emit(SafEntry("file", "file", false, 1))
      }).scan(jobs.get(id)!!, 20)
    }.apply { start() } }
    try {
      assertTrue(entered.await(5, java.util.concurrent.TimeUnit.SECONDS)); jobs.cancel("a")
    } finally { release.countDown(); threads.forEach { it.join(5000) } }
    assertTrue(threads.none { it.isAlive }); assertEquals(2, results.size)
    assertTrue(results["a"]!!.cancelled); assertEquals(0, results["a"]!!.files.size)
    assertFalse(results["b"]!!.cancelled); assertEquals(1, results["b"]!!.files.size)
  }
}
