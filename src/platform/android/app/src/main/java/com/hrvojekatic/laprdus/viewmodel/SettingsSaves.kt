package com.hrvojekatic.laprdus.viewmodel

import com.hrvojekatic.laprdus.data.SettingsRepository
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

/**
 * The changes of the settings screen on their way to the storage.
 *
 * Saves run one after the other, off the main thread, in the order the user
 * made them. The writer is not tied to the ViewModel: a change made just
 * before leaving the screen is still saved. Everything here but the writing
 * itself is called on the main thread.
 */
internal class SettingsSaves(
    private val settings: SettingsRepository,
    private val onError: (Exception) -> Unit,
) {
    private val writes = Channel<suspend (SettingsRepository) -> Unit>(Channel.UNLIMITED)

    /**
     * How many saves were queued and how many are done. While they differ,
     * what the storage holds is older than what the screen shows.
     */
    private var queued = 0
    private val written = MutableStateFlow(0)

    init {
        CoroutineScope(SupervisorJob() + Dispatchers.IO).launch {
            for (write in writes) {
                try {
                    write(settings)
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    onError(e)
                }
                written.update { it + 1 }
            }
        }
    }

    fun add(write: suspend (SettingsRepository) -> Unit) {
        if (writes.trySend(write).isSuccess) queued++
    }

    /** The writer finishes what is queued, then ends. */
    fun close() {
        writes.close()
    }

    /**
     * Hands the saved settings to [show], now and after every change, first to
     * [prepare], which may take its time.
     *
     * A slider moved twice quickly is saved twice, and the first value came
     * back from the storage while the second was still on its way: the slider
     * jumped back, and the next step started from there (ISSUES.md I-134). So
     * nothing is shown before every queued change is saved, and the settings
     * are read anew then: a write is done before its value comes through
     * [SettingsRepository.allSettings].
     */
    suspend fun followSaved(
        prepare: suspend (SettingsRepository.TTSSettings) -> Unit,
        show: (SettingsRepository.TTSSettings) -> Unit,
    ) {
        combine(settings.allSettings.distinctUntilChanged(), written) { _, _ -> }.collect {
            val count = queued
            if (written.value != count) return@collect
            val saved = settings.allSettings.first()
            prepare(saved)
            // Changed meanwhile: the end of that save comes here again
            if (queued == count) show(saved)
        }
    }
}
