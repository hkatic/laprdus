package com.hrvojekatic.laprdus.ui.settings

import com.hrvojekatic.laprdus.tts.VoiceInfo
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SettingFormatTest {

    @Test
    fun steps_countThePositionsBetweenTheEnds() {
        // 0-100 in steps of 5: 20 intervals, 19 positions between the ends.
        // The rate, pitch and acceleration are positions on that scale too.
        assertEquals(19, SettingFormat.steps(0f..100f, SettingFormat.PERCENT_STEP))
        assertEquals(19, SettingFormat.steps(0f..1f, SettingFormat.FRACTION_STEP))
        assertEquals(39, SettingFormat.steps(0f..2000f, SettingFormat.PAUSE_STEP))
        assertEquals(
            75, SettingFormat.steps(SettingFormat.WORD_PAUSE_POSITIONS, SettingFormat.WORD_PAUSE_POSITION_STEP)
        )
    }

    @Test
    fun thePauseBetweenWords_isFineBelow200Milliseconds() {
        // 5 ms a step up to 200 ms, 50 ms from there to 2000
        val pauses = (0..76).map { SettingFormat.wordPause(it.toFloat()) }
        assertEquals((0..200 step 5) + (250..2000 step 50), pauses)
        pauses.forEachIndexed { position, pause ->
            assertEquals(position.toFloat(), SettingFormat.wordPausePosition(pause), 1e-4f)
        }
        // Every pause comes back as it is, one between two steps too
        for (pause in 0..2000) {
            assertEquals(pause, SettingFormat.wordPause(SettingFormat.wordPausePosition(pause)))
        }
        // Outside the scale, and nonsense, stay on it
        assertEquals(2000, SettingFormat.wordPause(90f))
        assertEquals(0, SettingFormat.wordPause(-3f))
        assertEquals(0, SettingFormat.wordPause(Float.NaN))
        assertEquals(76f, SettingFormat.wordPausePosition(9000))
        assertEquals(0f, SettingFormat.wordPausePosition(-1))
    }

    @Test
    fun snap_landsOnAStep_withoutFloatNoise() {
        assertEquals(1.05f, SettingFormat.snap(1.0612f, VoiceInfo.FORMANT_RANGE, 0.05f))
        assertEquals(1.0f, SettingFormat.snap(1.024f, VoiceInfo.FORMANT_RANGE, 0.05f))
        assertEquals(0.25f, SettingFormat.snap(0.1f, VoiceInfo.FORMANT_RANGE, 0.05f))
        assertEquals(4.0f, SettingFormat.snap(9f, VoiceInfo.FORMANT_RANGE, 0.05f))
        assertEquals(150f, SettingFormat.snap(163f, 0f..2000f, 50f))
        assertEquals(55f, SettingFormat.snap(53f, 0f..100f, 5f))
    }

    @Test
    fun theScale_hasItsEndsAndItsMiddle() {
        // 50 % is the normal 1.0 on every range, 0 % and 100 % the ends
        for (range in listOf(VoiceInfo.FORMANT_RANGE, VoiceInfo.RECORDED_RANGE, 0.5f..3.0f)) {
            assertEquals(1.0f, SettingFormat.value(50f, range))
            assertEquals(range.start, SettingFormat.value(0f, range), 1e-6f)
            assertEquals(range.endInclusive, SettingFormat.value(100f, range), 1e-6f)
            assertEquals(50f, SettingFormat.position(1.0f, range))
            assertEquals(0f, SettingFormat.position(range.start, range), 1e-4f)
            assertEquals(100f, SettingFormat.position(range.endInclusive, range), 1e-4f)
        }
        // Outside the scale, and nonsense, stay on it
        assertEquals(4.0f, SettingFormat.value(130f, VoiceInfo.FORMANT_RANGE))
        assertEquals(0.25f, SettingFormat.value(-5f, VoiceInfo.FORMANT_RANGE))
        assertEquals(1.0f, SettingFormat.value(Float.NaN, VoiceInfo.FORMANT_RANGE))
        assertEquals(100f, SettingFormat.position(9f, VoiceInfo.FORMANT_RANGE))
        assertEquals(50f, SettingFormat.position(Float.NaN, VoiceInfo.FORMANT_RANGE))
    }

    @Test
    fun theScale_isGeometricAndTheEnginesOwn() {
        // The values of laprdus::params's tests: a step of 5 % is a ratio of
        // 4^(1/10) on 0.25-4.0, 75 % is 2.0, and 1.5 lies at 64.6 %
        assertEquals(2.0f, SettingFormat.value(75f, VoiceInfo.FORMANT_RANGE), 1e-5f)
        assertEquals(0.5f, SettingFormat.value(25f, VoiceInfo.FORMANT_RANGE), 1e-5f)
        assertEquals(1.148698f, SettingFormat.value(55f, VoiceInfo.FORMANT_RANGE), 1e-5f)
        assertEquals(64.624f, SettingFormat.position(1.5f, VoiceInfo.FORMANT_RANGE), 1e-3f)
        assertEquals(0.70710677f, SettingFormat.value(25f, 0.5f..3.0f), 1e-5f)
        // Every position of the slider comes back from its value
        for (step in 0..20) {
            val p = step * SettingFormat.PERCENT_STEP
            for (range in listOf(VoiceInfo.FORMANT_RANGE, VoiceInfo.RECORDED_RANGE, 0.5f..3.0f)) {
                assertEquals(p, SettingFormat.position(SettingFormat.value(p, range), range), 1e-3f)
            }
        }
    }

    @Test
    fun sameStep_toleratesFloatError() {
        assertTrue(SettingFormat.sameStep(1.0f, 1.0000001f, 0.05f))
        assertFalse(SettingFormat.sameStep(1.0f, 1.05f, 0.05f))
    }

    @Test
    fun topWordsPerMinute_scalesTheTopOfTheAppsRange() {
        // The app's 2.0x scales the Laprdus rate; acceleration multiplies it.
        assertEquals(700, SettingFormat.topWordsPerMinute(175f, 1.0f, 2.0f, false, VoiceInfo.FORMANT_RANGE, true))
        // Forced: the Laprdus rate alone.
        assertEquals(175, SettingFormat.topWordsPerMinute(175f, 1.0f, 1.0f, true, VoiceInfo.FORMANT_RANGE, true))
        // Never above what the voice renders (8x formant, 4x recorded).
        assertEquals(1400, SettingFormat.topWordsPerMinute(175f, 4.0f, 3.0f, false, VoiceInfo.FORMANT_RANGE, true))
        assertEquals(700, SettingFormat.topWordsPerMinute(175f, 2.0f, 3.0f, false, VoiceInfo.RECORDED_RANGE, false))
    }

    @Test
    fun fractionToPercent_rounds() {
        assertEquals(50, SettingFormat.fractionToPercent(0.5f))
        assertEquals(83, SettingFormat.fractionToPercent(0.8299f))
    }
}
