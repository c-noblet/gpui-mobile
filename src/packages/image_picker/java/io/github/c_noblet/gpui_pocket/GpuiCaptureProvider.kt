// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.OpenableColumns
import java.io.File
import java.io.FileNotFoundException

/**
 * Lends the camera app one file of the cache to write a picture into. Android
 * requirement: without a media store permission a file is shared through a provider.
 * It must not be exported: only an app granted the address by an Intent reaches it.
 */
class GpuiCaptureProvider : ContentProvider() {
    override fun onCreate() = true

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor =
        ParcelFileDescriptor.open(file(uri), ParcelFileDescriptor.parseMode(mode))

    override fun getType(uri: Uri) = "image/jpeg"

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor {
        val file = file(uri)
        return MatrixCursor(arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE)).apply {
            addRow(arrayOf<Any>(file.name, file.length()))
        }
    }

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<out String>?) = 0

    override fun delete(uri: Uri, selection: String?, args: Array<out String>?) = 0

    // A decoded segment may hold "/", which must not leave the folder.
    private fun file(uri: Uri): File {
        val name = uri.lastPathSegment
        if (name == null || '/' in name || name.startsWith(".")) throw FileNotFoundException("$uri")
        return File(File(context!!.cacheDir, "gpui_capture"), name)
    }
}
