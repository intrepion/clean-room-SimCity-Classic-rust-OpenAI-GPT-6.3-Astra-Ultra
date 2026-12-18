package org.ebbstreet.game

/** Turns monotonic elapsed time into a request for a whole number of engine ticks. */
class Clock {
    var playing = false
        private set
    private var previous = 0L
    private var fraction = 0L

    fun toggle(now: Long) {
        previous = now
        playing = !playing
    }

    fun advanceTo(now: Long, tick: Long = 0L): String? {
        if (!playing) return null
        fraction += (now - previous) * speed
        previous = now
        val ticks = fraction / 100
        fraction %= 100
        if (tick < 6000L && tick + ticks >= 6000L) {
            pause()
            return "advance ${6000L - tick}"
        }
        return if (ticks > 0) "advance $ticks" else null
    }

    var speed = 1
        private set

    fun pause() { playing = false }
    fun faster() { speed = minOf(16, speed * 4) }
    fun slower() { speed = maxOf(1, speed / 4) }

    fun jump(tick: Long): String {
        pause()
        return "advance ${300L - tick % 300L}"
    }
}
