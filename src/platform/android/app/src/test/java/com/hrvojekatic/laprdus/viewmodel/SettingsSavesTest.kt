package com.hrvojekatic.laprdus.viewmodel

import com.hrvojekatic.laprdus.data.SettingsRepository
import io.mockk.coEvery
import io.mockk.every
import io.mockk.mockk
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.cancel
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.StandardTestDispatcher
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import java.io.IOException

/**
 * The settings screen shows what the user chose while it is being saved, and
 * what the storage holds once it is. ([SettingsViewModel] itself needs the
 * native library, which there is none of here.)
 */
@OptIn(ExperimentalCoroutinesApi::class)
class SettingsSavesTest {

    private val main = StandardTestDispatcher()
    private val screen = CoroutineScope(main)
    private val stored = MutableStateFlow(SettingsRepository.TTSSettings())

    /** Every write waits for one of these; a failure is what the write throws. */
    private val gate = Channel<IOException?>(Channel.UNLIMITED)
    private lateinit var saves: SettingsSaves

    @Volatile
    private var error: Exception? = null
    private var speed = Float.NaN

    @Before
    fun setup() {
        val repository = mockk<SettingsRepository>()
        every { repository.allSettings } returns stored
        coEvery { repository.setSpeed(any()) } coAnswers {
            gate.receive()?.let { throw it }
            stored.value = stored.value.copy(speed = firstArg())
        }
        saves = SettingsSaves(repository) { error = it }
        screen.launch { saves.followSaved({}) { speed = it.speed } }
        until { speed == stored.value.speed }
    }

    @After
    fun cleanup() {
        saves.close()
        screen.cancel()
    }

    /** What the ViewModel does for a step of the slider. */
    private fun move(value: Float) {
        speed = value
        saves.add { it.setSpeed(value) }
    }

    /** Runs the main thread until [condition] holds; the writer has a thread of its own. */
    private fun until(condition: () -> Boolean) {
        val end = System.nanoTime() + 5_000_000_000
        do {
            main.scheduler.advanceUntilIdle()
            if (condition()) return
            Thread.sleep(2)
        } while (System.nanoTime() < end)
        assertTrue("not within five seconds", condition())
    }

    /** The speeds shown while the main thread runs for a while. */
    private fun shown(): Set<Float> = buildSet {
        repeat(50) {
            main.scheduler.advanceUntilIdle()
            add(speed)
            Thread.sleep(2)
        }
    }

    @Test
    fun `a slider moved twice does not jump back to the value saved first`() {
        move(1.5f)
        move(2.0f)
        gate.trySend(null)
        until { stored.value.speed == 1.5f }
        assertEquals(setOf(2.0f), shown())
        gate.trySend(null)
        until { stored.value.speed == 2.0f }
        assertEquals(setOf(2.0f), shown())
    }

    @Test
    fun `a change made elsewhere is shown`() {
        move(1.5f)
        gate.trySend(null)
        until { stored.value.speed == 1.5f }
        stored.value = stored.value.copy(speed = 0.8f)
        until { speed == 0.8f }
    }

    @Test
    fun `a change that could not be saved is not shown as saved`() {
        val before = stored.value.speed
        move(1.5f)
        gate.trySend(IOException("full"))
        until { error != null && speed == before }
    }
}
