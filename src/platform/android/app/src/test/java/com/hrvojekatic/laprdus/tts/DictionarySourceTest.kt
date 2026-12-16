package com.hrvojekatic.laprdus.tts

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

/**
 * I-23: an engine outlives the service that uses it, so a service started
 * again must tell whether the dictionaries its engine read are older than
 * the files.
 */
class DictionarySourceTest {

    private val dir = File("/data/user_de/0/com.hrvojekatic.laprdus/files")
    private val read = DictionarySource(writes = 3, dir = dir, enabled = true)

    @Test
    fun `the dictionaries read at the current count are not stale`() {
        assertFalse(DictionarySource.isStale(read, initialized = true, now = read.copy()))
    }

    @Test
    fun `a file written since the engine read them makes them stale`() {
        // The service was not running when the app saved the entry
        assertTrue(DictionarySource.isStale(read, initialized = true, now = read.copy(writes = 4)))
    }

    @Test
    fun `the switch or the folder changed since the engine read them makes them stale`() {
        assertTrue(DictionarySource.isStale(read, initialized = true, now = read.copy(enabled = false)))
        assertTrue(DictionarySource.isStale(read, initialized = true, now = read.copy(dir = null)))
    }

    @Test
    fun `an engine that never read them with a voice loaded reads them`() {
        assertTrue(DictionarySource.isStale(null, initialized = true, now = read))
    }

    @Test
    fun `an engine without a voice has nothing to reload`() {
        // Its first voice load reads the dictionaries
        assertFalse(DictionarySource.isStale(null, initialized = false, now = read))
        assertFalse(DictionarySource.isStale(read, initialized = false, now = read.copy(writes = 9)))
    }
}
