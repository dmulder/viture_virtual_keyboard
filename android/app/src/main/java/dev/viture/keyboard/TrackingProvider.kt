package dev.viture.keyboard

/** No provider may invent metric depth from monocular normalized coordinates. */
interface TrackingProvider : AutoCloseable {
    val status: String
    fun start(onFrame: (TrackingFrame) -> Unit, onLoss: () -> Unit)
}
data class Joint(val x: Float, val y: Float, val z: Float, val valid: Boolean, val confidence: Float?)
data class Hand(val left: Boolean, val joints: List<Joint>)
data class TrackingFrame(val monotonicNs: Long, val space: String, val metric: Boolean, val hands: List<Hand>)

/** Deliberately unavailable until VITURE confirms a supported standalone lifecycle. */
class VitureProvider : TrackingProvider {
    override val status = "Unavailable: standalone skeletal API and background lifecycle require vendor confirmation"
    override fun start(onFrame: (TrackingFrame) -> Unit, onLoss: () -> Unit) { onLoss() }
    override fun close() {}
}
