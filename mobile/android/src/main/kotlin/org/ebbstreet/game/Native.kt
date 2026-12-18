package org.ebbstreet.game

object Native {
    init {
        System.loadLibrary("ebbstreet_mobile")
    }

    external fun command(input: String): String
    external fun rgba(): ByteArray?
}
