# engine/python/prismsplit_backends/mdx.py
import json
import os
from typing import Tuple

import librosa
import numpy as np
import onnxruntime as ort
import soundfile as sf
from prismsplit_protocol import progress_event

from prismsplit_backends.base import BackendBase


class MdxBackend(BackendBase):
    name = "mdx"

    def preprocess(self, audio: np.ndarray) -> np.ndarray:
        """Normalize audio to [-1, 1]."""
        max_val = np.max(np.abs(audio))
        if max_val > 0:
            audio = audio / max_val
        return audio.astype(np.float32)

    def run_inference(
        self, audio: np.ndarray, model_path: str
    ) -> Tuple[np.ndarray, np.ndarray]:
        """
        Separate audio into vocals and instrumental.
        """
        # Ensure stereo
        if audio.ndim == 1:
            audio = np.stack([audio, audio])
        elif audio.shape[0] != 2:
            audio = audio.T

        # Preprocess
        audio = self.preprocess(audio)

        # Run inference
        session = ort.InferenceSession(
            model_path, providers=["CUDAExecutionProvider", "CPUExecutionProvider"]
        )
        input_name = session.get_inputs()[0].name
        output_names = [o.name for o in session.get_outputs()]

        ort_inputs = {input_name: np.expand_dims(audio, 0)}
        ort_outs = session.run(output_names, ort_inputs)

        # Process outputs
        mask = ort_outs[0][0]  # Vocal mask
        vocals = audio * mask
        instrumental = audio * (1 - mask)

        return vocals, instrumental

    def separate(self, request: dict) -> dict:
        job_id = str(request.get("job_id", "unknown"))
        input_path = str(request.get("input_path", ""))
        model_path = str(request.get("model_path", ""))
        output_dir = str(request.get("output_dir", ""))

        if not input_path or not os.path.exists(input_path):
            raise ValueError(f"Input file not found: {input_path}")

        if not model_path or not os.path.exists(model_path):
            raise ValueError(f"Model file not found: {model_path}")

        # 1. Load Audio
        print(json.dumps(progress_event(job_id, "Loading audio", 20.0)))
        audio, sr = librosa.load(input_path, sr=44100, mono=False)

        # 2. Process
        print(json.dumps(progress_event(job_id, "Running ONNX inference", 50.0)))
        vocals, instrumental = self.run_inference(audio, model_path)

        # 3. Save Outputs
        print(json.dumps(progress_event(job_id, "Saving stems", 80.0)))
        base_name = os.path.splitext(os.path.basename(input_path))[0]

        vocals_path = os.path.join(output_dir, f"{base_name}_(Vocals).wav")
        instrumental_path = os.path.join(output_dir, f"{base_name}_(Instrumental).wav")

        sf.write(vocals_path, vocals.T, sr)
        sf.write(instrumental_path, instrumental.T, sr)

        print(json.dumps(progress_event(job_id, "Complete", 100.0)))

        return {
            "vocals_path": vocals_path,
            "instrumental_path": instrumental_path,
        }
