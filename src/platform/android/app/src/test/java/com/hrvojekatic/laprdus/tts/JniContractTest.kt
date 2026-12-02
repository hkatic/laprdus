package com.hrvojekatic.laprdus.tts

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test
import java.io.File
import java.lang.reflect.Modifier

/**
 * The contract between the Kotlin classes and the native library
 * (`src/platform/android/native/src/lib.rs`), read from the Rust source: the
 * JVM tests never load the library, and a mismatch shows only on a device,
 * where it throws an `Error` that nothing catches. On 2026-12-02 (I-10)
 * `VoiceInfo` had gained a constructor parameter the library did not pass:
 * the app and the speech service crashed at every start.
 *
 * - The constructor `nativeGetVoiceInfo` calls (`VOICE_INFO_CONSTRUCTOR`)
 *   exists on [VoiceInfo].
 * - The method the library calls on the sink of a streaming synthesis
 *   (`onAudio`) exists on [LaprdusTTS.AudioSink] with that signature.
 * - Every `external fun` of [LaprdusTTS] has its exported function in the
 *   library (else `UnsatisfiedLinkError`), and every exported function of
 *   the class has its `external fun`.
 */
class JniContractTest {

    private val source: String by lazy { librarySource().readText() }

    @Test
    fun `the VoiceInfo constructor the library calls exists`() {
        val className = rustString("VOICE_INFO_CLASS")
        assertEquals(VoiceInfo::class.java.name, className.replace('/', '.'))
        val descriptor = rustString("VOICE_INFO_CONSTRUCTOR")
        val (parameters, returned) = parse(descriptor)
        assertEquals("a constructor returns V", Void.TYPE, returned)
        try {
            VoiceInfo::class.java.getDeclaredConstructor(*parameters.toTypedArray())
        } catch (e: NoSuchMethodException) {
            fail(
                "VoiceInfo has no constructor $descriptor (VOICE_INFO_CONSTRUCTOR in lib.rs); it has " +
                    VoiceInfo::class.java.declaredConstructors.joinToString { constructor ->
                        constructor.parameterTypes.joinToString(prefix = "(", postfix = ")") { it.simpleName }
                    }
            )
        }
    }

    @Test
    fun `the sink method the library calls exists`() {
        val call = Regex("""call_method\(&sink, "([A-Za-z]+)", "([^"]+)"""").find(source)
            ?: error("lib.rs no longer calls a method on the sink: update this test")
        val (name, descriptor) = call.destructured
        val (parameters, returned) = parse(descriptor)
        val method = try {
            LaprdusTTS.AudioSink::class.java.getMethod(name, *parameters.toTypedArray())
        } catch (e: NoSuchMethodException) {
            fail("LaprdusTTS.AudioSink has no method $name$descriptor, which lib.rs calls")
            return
        }
        assertEquals("the return type of $name$descriptor", returned, method.returnType)
    }

    @Test
    fun `every native method has its exported function and every export its native method`() {
        val prefix = "Java_com_hrvojekatic_laprdus_tts_LaprdusTTS_"
        val declared = LaprdusTTS::class.java.declaredMethods
            .filter { Modifier.isNative(it.modifiers) }
            .map { it.name }
            .toSortedSet()
        val exported = Regex("""fn ${prefix}([A-Za-z0-9]+)\(""").findAll(source).map { it.groupValues[1] }.toSortedSet()
        assertTrue("found the native methods (${declared.size})", declared.size > 20)
        assertEquals("external funs of LaprdusTTS without an export in lib.rs", emptySet<String>(), declared - exported)
        assertEquals("exports of lib.rs without an external fun in LaprdusTTS", emptySet<String>(), exported - declared)
    }

    @Test
    fun `the descriptor parser reads what the library writes`() {
        val (parameters, returned) = parse("(Ljava/lang/String;F[BZLjava/util/Map;)V")
        assertEquals(
            listOf(String::class.java, java.lang.Float.TYPE, ByteArray::class.java, java.lang.Boolean.TYPE, Map::class.java),
            parameters
        )
        assertEquals(Void.TYPE, returned)
    }

    // ==========================================================================
    // Reading lib.rs
    // ==========================================================================

    /** lib.rs, found from the module folder Gradle runs the tests in (`app/`). */
    private fun librarySource(): File {
        var folder: File? = File(System.getProperty("user.dir")).absoluteFile
        while (folder != null) {
            for (relative in listOf("native/src/lib.rs", "src/platform/android/native/src/lib.rs")) {
                val file = File(folder, relative)
                if (file.isFile) return file
            }
            folder = folder.parentFile
        }
        error("src/platform/android/native/src/lib.rs not found above ${System.getProperty("user.dir")}")
    }

    /** The value of a `const NAME: &str = "...";` of lib.rs, its line continuations joined. */
    private fun rustString(name: String): String {
        val start = source.indexOf("const $name: &str = \"")
        if (start < 0) error("lib.rs has no const $name: update this test")
        val from = source.indexOf('"', start) + 1
        val to = source.indexOf("\";", from)
        return source.substring(from, to).replace(Regex("""\\\n\s*"""), "")
    }

    /** The parameter types and the return type of a JNI method descriptor. */
    private fun parse(descriptor: String): Pair<List<Class<*>>, Class<*>> {
        require(descriptor.startsWith("(")) { "not a method descriptor: $descriptor" }
        var at = 1
        fun type(): Class<*> {
            val code = descriptor[at++]
            return when (code) {
                'Z' -> java.lang.Boolean.TYPE
                'B' -> java.lang.Byte.TYPE
                'C' -> Character.TYPE
                'S' -> java.lang.Short.TYPE
                'I' -> Integer.TYPE
                'J' -> java.lang.Long.TYPE
                'F' -> java.lang.Float.TYPE
                'D' -> java.lang.Double.TYPE
                'V' -> Void.TYPE
                'L' -> {
                    val end = descriptor.indexOf(';', at)
                    val name = descriptor.substring(at, end).replace('/', '.')
                    at = end + 1
                    Class.forName(name)
                }
                '[' -> java.lang.reflect.Array.newInstance(type(), 0).javaClass
                else -> error("unknown type '$code' in $descriptor")
            }
        }
        val parameters = mutableListOf<Class<*>>()
        while (descriptor[at] != ')') parameters += type()
        at++
        val returned = type()
        require(at == descriptor.length) { "trailing characters in $descriptor" }
        return parameters to returned
    }
}
