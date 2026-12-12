# engine/python/prismsplit_backends/base.py
import os
import subprocess


SUPPORTED_EXPORT_FORMATS = {"wav", "flac", "mp3"}


def save_stem_audio(
    output_dir: str,
    stem_base_name: str,
    audio,
    sr: int,
    fmt: str = "wav",
) -> str:
    """Write a stereo stem array to WAV, FLAC, or MP3 (via ffmpeg)."""
    import soundfile as sf

    normalized = (fmt or "wav").strip().lower()
    if normalized not in SUPPORTED_EXPORT_FORMATS:
        normalized = "wav"

    out_path = os.path.join(output_dir, f"{stem_base_name}.{normalized}")
    if normalized in ("wav", "flac"):
        sf.write(out_path, audio.T, sr)
        return out_path

    tmp_wav = os.path.join(output_dir, f"{stem_base_name}.tmp.wav")
    try:
        sf.write(tmp_wav, audio.T, sr)
        try:
            subprocess.run(
                [
                    "ffmpeg",
                    "-y",
                    "-i",
                    tmp_wav,
                    "-codec:a",
                    "libmp3lame",
                    "-qscale:a",
                    "2",
                    out_path,
                ],
                check=True,
                capture_output=True,
            )
        except FileNotFoundError as exc:
            raise RuntimeError("MP3 export requires ffmpeg on PATH") from exc
    finally:
        if os.path.exists(tmp_wav):
            try:
                os.remove(tmp_wav)
            except OSError:
                pass

    return out_path


class BackendBase:
    name = "base"

    def separate(self, request: dict) -> dict:
        raise NotImplementedError
