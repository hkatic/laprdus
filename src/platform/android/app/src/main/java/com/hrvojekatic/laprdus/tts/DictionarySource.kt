package com.hrvojekatic.laprdus.tts

import java.io.File

/**
 * What decides which dictionaries an engine reads: the count of user
 * dictionary writes in this process ([com.hrvojekatic.laprdus.data.DictionaryRepository.changes]),
 * the folder of the user's dictionaries and the switch that turns them on.
 * [LaprdusTTS] keeps the one it last read them from (I-23).
 */
internal data class DictionarySource(val writes: Long, val dir: File?, val enabled: Boolean) {
    companion object {
        /**
         * Whether an engine that read its dictionaries from [read] must read
         * them again to have [now]'s. An engine with no voice has nothing to
         * reload: its first voice load reads them.
         */
        fun isStale(read: DictionarySource?, initialized: Boolean, now: DictionarySource): Boolean =
            initialized && read != now
    }
}
