package dev.viture.keyboard

/** Optional JNI bridge. Caller must deliver already calibrated, metric surface coordinates.
 * Calls and close are serialized. Never attach replay input to Android delivery automatically.
 */
class NativeEngine : AutoCloseable {
    companion object {
        val available: Boolean = try { System.loadLibrary("surface_bridge"); true } catch (_: UnsatisfiedLinkError) { false }
    }
    private external fun create(): Long
    private external fun destroy(handle: Long)
    private external fun frame(handle: Long, time: Double, samples: DoubleArray): String
    private external fun control(handle: Long, command: Int, time: Double): String
    private var handle = if (available) create() else 0L
    @Synchronized fun process(monotonicNs: Long, calibratedTips: DoubleArray): List<String> {
        check(handle != 0L) { "Native engine unavailable or closed" }
        require(calibratedTips.size == 40)
        return frame(handle, monotonicNs/1e9, calibratedTips).lineSequence().filter { it.isNotBlank() }.toList()
    }
    @Synchronized fun command(command: Int, monotonicNs: Long): List<String> {
        check(handle != 0L)
        return control(handle,command,monotonicNs/1e9).lineSequence().filter { it.isNotBlank() }.toList()
    }
    @Synchronized override fun close() { if(handle != 0L) { destroy(handle);handle=0L } }
}
