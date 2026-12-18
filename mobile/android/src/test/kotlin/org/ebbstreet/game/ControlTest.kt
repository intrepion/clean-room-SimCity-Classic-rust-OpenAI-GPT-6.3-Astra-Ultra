package org.ebbstreet.game

fun main() {
    val clock = Clock()
    check(clock.advanceTo(500L) == null)
    clock.toggle(500L)
    check(clock.advanceTo(599L) == null)
    check(clock.advanceTo(623L) == "advance 1")
    check(clock.advanceTo(700L) == "advance 1")

    clock.pause()
    check(clock.advanceTo(500000L) == null)
    clock.toggle(500000L)
    clock.faster()
    check(clock.advanceTo(500100L) == "advance 4")
    clock.faster()
    check(clock.advanceTo(500200L) == "advance 16")
    clock.slower()
    check(clock.advanceTo(500300L) == "advance 4")
    check(clock.jump(307L) == "advance 293")
    check(!clock.playing)
    check(clock.jump(600L) == "advance 300")
    clock.toggle(600000L)
    check(clock.advanceTo(600100L, 5999L) == "advance 1")
    check(!clock.playing)
    clock.toggle(700000L)
    check(clock.advanceTo(700100L, 6000L) == "advance 4")

    val directory = kotlin.io.path.createTempDirectory("ebbstreet-android").toFile()
    try {
        val saves = SaveFiles(directory)
        val first = saves.store(42, "abcdef0123456789", "original")
        check(saves.store(42, "abcdef0123456789", "divergent") != first)
        check(saves.list().size == 2 && first.readText() == "original")
        check(saves.store(42, "abcdef0123456789", "original") == first)
        check(SaveFiles.read("é".byteInputStream()) == "é")
        check(runCatching { SaveFiles.read(ByteArray(4 * 1024 * 1024 + 1).inputStream()) }.isFailure)
    } finally {
        directory.deleteRecursively()
    }
}
