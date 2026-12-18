package org.ebbstreet.game

import java.io.File
import java.io.ByteArrayOutputStream
import java.io.InputStream
import java.nio.file.FileAlreadyExistsException
import java.nio.file.Files
import java.nio.file.StandardOpenOption

/** Snapshots are immutable. A repeated tick and hash need not mean identical command history. */
class SaveFiles(private val directory: File) {
    fun store(tick: Long, hash: String, data: String): File {
        require(hash.matches(Regex("[a-f0-9]{16}")))
        Files.createDirectories(directory.toPath())
        var version = 0
        while (true) {
            val file = File(directory, "ebb-$tick-$hash-$version.json")
            try {
                Files.write(file.toPath(), data.toByteArray(), StandardOpenOption.CREATE_NEW)
                return file
            } catch (_: FileAlreadyExistsException) {
                if (file.readText() == data) return file
                version++
            }
        }
    }

    fun list(): List<File> = directory.listFiles().orEmpty()
        .filter { it.extension == "json" }.sortedByDescending { it.lastModified() }

    companion object {
        /** Document providers may not report a trustworthy length. Limit the stream itself. */
        fun read(input: InputStream): String {
            val data = ByteArrayOutputStream()
            val buffer = ByteArray(8192)
            while (true) {
                val count = input.read(buffer)
                if (count < 0) return data.toByteArray().decodeToString(throwOnInvalidSequence = true)
                require(data.size() + count <= 4 * 1024 * 1024) { "Save exceeds 4 MiB" }
                data.write(buffer, 0, count)
            }
        }
    }
}
