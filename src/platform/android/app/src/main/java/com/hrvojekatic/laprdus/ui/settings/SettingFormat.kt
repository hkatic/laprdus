package com.hrvojekatic.laprdus.ui.settings

import kotlin.math.abs
import kotlin.math.ln
import kotlin.math.pow
import kotlin.math.roundToInt

/**
 * Steps, scale and numbers of the settings sliders. Plain Kotlin, so the JVM
 * tests check them.
 *
 * Every slider shows and says a percentage, the pauses their milliseconds
 * (the maintainer's request of 2026-12-02: never a setting's own value such
 * as "1,5x"). Every slider moves in steps of a size that suits its setting
 * (5 % for a percentage, 50 ms for a pause, 5 ms for a short pause between
 * words: [wordPause]). One TalkBack swipe or volume key press moves one step: without steps Compose moves a slider by a
 * twentieth of its range, which gave rates such as 1.19x.
 */
object SettingFormat {

    /** The step of a slider over 0.0-1.0 shown in percent (volume, inflection). */
    const val FRACTION_STEP = 0.05f

    /**
     * The step of a 0-100 slider: voice quality, spelling speed, and the
     * position of the rate, pitch and acceleration ([position]).
     */
    const val PERCENT_STEP = 5f

    /** The middle of the slider scale: a multiplier of 1.0. */
    const val SCALE_MIDDLE = 50f

    /** The top of the slider scale. */
    const val SCALE_MAX = 100f

    /** The step of a pause slider, ms. */
    const val PAUSE_STEP = 50f

    /**
     * The pause between words is heard at a few milliseconds, so its slider
     * is fine at the bottom: 5 ms a step up to 200 ms, [PAUSE_STEP] from
     * there to 2000 (the maintainer's request of 2026-12-22). It moves in
     * positions, a step each: 76 TalkBack swipes from end to end, where
     * 5 ms all the way would be 400.
     */
    val WORD_PAUSE_POSITIONS = 0f..76f

    /** The step of [WORD_PAUSE_POSITIONS]. */
    const val WORD_PAUSE_POSITION_STEP = 1f

    private const val WORD_PAUSE_FINE_STEP = 5f
    private const val WORD_PAUSE_FINE_POSITIONS = 40f
    private const val WORD_PAUSE_FINE_TOP = WORD_PAUSE_FINE_STEP * WORD_PAUSE_FINE_POSITIONS

    /**
     * The pause between words, ms, at a slider [position]. Apple's
     * `VoiceCatalog.wordPause(position:)`: change the two together.
     */
    fun wordPause(position: Float): Int {
        val p = if (position.isFinite()) position.coerceIn(WORD_PAUSE_POSITIONS) else 0f
        val pause = if (p <= WORD_PAUSE_FINE_POSITIONS) {
            p * WORD_PAUSE_FINE_STEP
        } else {
            WORD_PAUSE_FINE_TOP + (p - WORD_PAUSE_FINE_POSITIONS) * PAUSE_STEP
        }
        return pause.roundToInt()
    }

    /**
     * The slider position of a pause between words: [wordPause]'s inverse. A
     * pause between two steps lies between two positions, so it is shown as
     * it is.
     */
    fun wordPausePosition(pauseMs: Int): Float {
        val position = if (pauseMs <= WORD_PAUSE_FINE_TOP) {
            pauseMs / WORD_PAUSE_FINE_STEP
        } else {
            WORD_PAUSE_FINE_POSITIONS + (pauseMs - WORD_PAUSE_FINE_TOP) / PAUSE_STEP
        }
        return position.coerceIn(WORD_PAUSE_POSITIONS)
    }

    /**
     * The number of positions between the ends of [range] for [step], as
     * Compose's `Slider(steps = ...)` counts them (the ends excluded).
     */
    fun steps(range: ClosedFloatingPointRange<Float>, step: Float): Int {
        val intervals = ((range.endInclusive - range.start) / step).roundToInt()
        return (intervals - 1).coerceAtLeast(0)
    }

    /**
     * [value] moved to the nearest step of [range], with the float error of
     * the step arithmetic rounded away (1.05, not 1.0500001).
     */
    fun snap(value: Float, range: ClosedFloatingPointRange<Float>, step: Float): Float {
        val clamped = value.coerceIn(range)
        val index = ((clamped - range.start) / step).roundToInt()
        val snapped = range.start + index * step
        return ((snapped * 10_000f).roundToInt() / 10_000f).coerceIn(range)
    }

    /** Whether two slider values are the same step. */
    fun sameStep(a: Float, b: Float, step: Float): Boolean = abs(a - b) < step / 2

    /**
     * The multiplier of a slider [position] of 0-100 over [range]: 50 is 1.0,
     * 0 the bottom of the range and 100 its top, each half geometric, so that
     * equal steps are equal ratios (0.25-4.0: x1.149 a step of 5 %). The
     * engine's `laprdus::params::slider_value()`, which the Windows
     * Configurator uses, and Apple's `VoiceCatalog.sliderValue()`: change the
     * three together.
     */
    fun value(position: Float, range: ClosedFloatingPointRange<Float>): Float {
        val p = if (position.isFinite()) position.coerceIn(0f, SCALE_MAX) else SCALE_MIDDLE
        val value = if (p < SCALE_MIDDLE) {
            range.start.pow((SCALE_MIDDLE - p) / SCALE_MIDDLE)
        } else {
            range.endInclusive.pow((p - SCALE_MIDDLE) / SCALE_MIDDLE)
        }
        return value.coerceIn(range)
    }

    /** The slider position (0-100) of a multiplier over [range]: [value]'s inverse. */
    fun position(value: Float, range: ClosedFloatingPointRange<Float>): Float {
        if (!value.isFinite()) return SCALE_MIDDLE
        val v = value.coerceIn(range)
        val p = if (v < 1f) {
            SCALE_MIDDLE - SCALE_MIDDLE * ln(v) / ln(range.start)
        } else {
            SCALE_MIDDLE + SCALE_MIDDLE * ln(v) / ln(range.endInclusive)
        }
        return p.coerceIn(0f, SCALE_MAX)
    }

    /** A 0.0-1.0 value as a whole percentage (0.5 → 50). */
    fun fractionToPercent(value: Float): Int = (value * 100).roundToInt()

    /**
     * Words per minute at the top of an app's rate range: the app's 2.0x
     * scales the Laprdus rate (the Laprdus rate alone when it is forced),
     * times the acceleration, up to the fastest rate the voice renders.
     */
    fun topWordsPerMinute(
        nominalWpm: Float,
        speed: Float,
        acceleration: Float,
        forceSpeed: Boolean,
        speedRange: ClosedFloatingPointRange<Float>,
        formantVoice: Boolean,
    ): Int {
        val rate = if (forceSpeed) speed else (2.0f * speed).coerceIn(speedRange)
        val fastest = if (formantVoice) 8.0f else 4.0f
        return (nominalWpm * (rate * acceleration).coerceAtMost(fastest)).roundToInt()
    }
}
