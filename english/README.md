# English practice on the outer screen

`flip5-ui --en` (source `ui/src/english.rs`): see a situation and the first letters, say the sentence, and the phone shows which words it understood. Sentences come back after 1, 3, 7, 16, 35 and 80 days. Speech is checked on the phone; recordings are never kept.

The four text files hold the lessons. `python3 mk.py` turns them into `out/lessons.json`, `python3 say.py` makes the sound with [Kokoro](https://huggingface.co/hexgrad/Kokoro-82M) (Apache-2.0) through sherpa-onnx 1.12.x. Copy `out/` to `/usr/local/share/flip5-english`.
