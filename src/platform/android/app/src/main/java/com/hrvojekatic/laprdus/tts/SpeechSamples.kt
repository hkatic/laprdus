package com.hrvojekatic.laprdus.tts

import android.content.Context
import com.hrvojekatic.laprdus.R

/** Samples are in the spoken language even when the interface uses another. */
object SpeechSamples {
    fun preview(context: Context, language: String): String = context.getString(when (Language.fromTag(language)) {
        Language.SERBIAN -> R.string.preview_sample_text_sr
        Language.BOSNIAN -> R.string.preview_sample_text_bs
        Language.SLOVENIAN -> R.string.preview_sample_text_sl
        Language.POLISH -> R.string.preview_sample_text_pl
        Language.SPANISH -> R.string.preview_sample_text_es
        Language.ENGLISH_US, Language.ENGLISH_GB, Language.ENGLISH_AU -> R.string.preview_sample_text_en
        else -> R.string.preview_sample_text_hr
    })

    fun system(context: Context, language: String): String = context.getString(when (Language.fromTag(language)) {
        Language.SERBIAN -> R.string.tts_sample_text_sr
        Language.BOSNIAN -> R.string.tts_sample_text_bs
        Language.SLOVENIAN -> R.string.tts_sample_text_sl
        Language.POLISH -> R.string.tts_sample_text_pl
        Language.SPANISH -> R.string.tts_sample_text_es
        Language.ENGLISH_US, Language.ENGLISH_GB, Language.ENGLISH_AU -> R.string.tts_sample_text_en
        else -> R.string.tts_sample_text_hr
    })
}
