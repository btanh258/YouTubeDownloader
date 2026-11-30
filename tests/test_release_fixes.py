import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import MagicMock, patch

from app import youtube_gui as gui


class ReleaseFixes(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.folder = Path(self.temp.name)
        self.app = MagicMock()

    def test_preview_preserves_playlist_url(self):
        url = 'https://www.youtube.com/watch?v=abc&list=PLexample'
        self.app.url_entry.get.return_value = url
        with patch.object(gui.threading, 'Thread') as thread:
            for playlist in (False, True):
                self.app.is_playlist_var.get.return_value = playlist
                gui.YouTubeDownloaderApp.fetch_info_thread(self.app)
                expected = url if playlist else url.split('&')[0]
                self.assertEqual(thread.call_args.kwargs['args'], (expected, playlist))
        self.app.url_entry.delete.assert_not_called()
        self.app.url_entry.insert.assert_not_called()

    def test_unavailable_destination_enables_retry(self):
        path = self.folder / 'regular-file'
        path.touch()
        gui.YouTubeDownloaderApp.download_video(self.app, 'url', 'choice', path / 'video', False)
        self.app.root.after.assert_any_call(0, self.app.download_btn.set_state, gui.tk.NORMAL)

    @unittest.skipUnless(sys.platform == 'win32', 'Windows installer prompt')
    def test_portable_choice_keeps_install_directory_untouched(self):
        exe = self.folder / 'portable' / gui.APP_NAME / 'YouTubeDownloader.exe'
        exe.parent.mkdir(parents=True)
        exe.touch()
        installed = self.folder / 'installed'
        with (patch.object(gui.sys, 'executable', str(exe)),
              patch.object(gui, 'is_frozen', return_value=True),
              patch.object(gui, 'install_dir', return_value=str(installed)),
              patch.object(gui.ctypes.windll.user32, 'MessageBoxW', return_value=7),
              patch.object(gui, 'register_protocol')):
            self.assertFalse(gui.maybe_install_and_relaunch())
            self.assertEqual(Path(gui.data_dir()), exe.parent)
        self.assertFalse(installed.exists())
        self.assertTrue((exe.parent / 'YouTubeDownloader.portable').is_file())

    def test_update_uses_only_the_matching_installer(self):
        release = {'tag': 'v2.4.2', 'assets': [
            {'name': 'YouTubeDownloader-v2.4.2.zip'},
            {'name': 'YouTubeDownloader-Setup-2.4.1.exe'}]}
        self.assertIsNone(gui.pick_update_asset(release))
        release['assets'].append({'name': 'YouTubeDownloader-Setup-2.4.2.exe'})
        self.assertEqual(gui.pick_update_asset(release), release['assets'][-1])

    @unittest.skipUnless(sys.platform == 'win32', 'Windows portable uninstaller')
    def test_portable_uninstall_preserves_user_files(self):
        import ctypes
        self.folder = self.folder / 'Portable installation with spaces'
        self.folder.mkdir()
        short_path = ctypes.create_unicode_buffer(32768)
        self.assertTrue(ctypes.windll.kernel32.GetShortPathNameW(
            str(self.folder), short_path, len(short_path)))
        internal = self.folder / '_internal'
        internal.mkdir()
        (self.folder / 'YouTubeDownloader.exe').touch()
        (internal / 'runtime.dll').touch()
        (self.folder / 'package-files.json').write_text(json.dumps(['_internal/runtime.dll']))
        for path in [self.folder / 'video.mp4', internal / 'music.mp3']:
            path.write_bytes(b'media')
        subprocess.run(['powershell.exe', '-NoProfile', '-ExecutionPolicy', 'Bypass',
                        '-File', gui.resource_path('uninstall_portable.ps1'),
                        '-AppDir', short_path.value, '-ParentId', '2147483647'], check=True)
        self.assertFalse((internal / 'runtime.dll').exists())
        self.assertFalse((self.folder / 'YouTubeDownloader.exe').exists())
        self.assertEqual((self.folder / 'video.mp4').read_bytes(), b'media')
        self.assertEqual((internal / 'music.mp3').read_bytes(), b'media')
