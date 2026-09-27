# Third-Party Notices

VNexus builds on the following open-source projects. None of them is bundled
with the installer: each component is downloaded on demand from the release
listed below, verified by SHA-256, stored in the VNexus data folder and used
unmodified.

## LunaTranslator

- Project: https://github.com/HIllya51/LunaTranslator
- Author: HIllya51 and contributors
- License: GNU General Public License v3.0
- Used for: the text hook engine (`LunaHost`, `LunaHook`) and its
  injection helper (`LunaSubprocess`). VNexus loads the hook host library
  and uses it to read text from running games.
- Version: v10.17.1.11 (`LunaTranslator_x64.zip`)

The text-processing filters, the OpenAI-compatible prompt placeholders and
the Google Translate request format in VNexus are reimplementations modeled
on LunaTranslator's behavior.

## Magpie

- Project: https://github.com/Blinue/Magpie
- Author: Blinue and contributors
- License: GNU General Public License v3.0
- Used for: window upscaling, launched as a separate process through the
  Magpie build included in the LunaTranslator release.

## Locale Emulator

- Project: https://github.com/xupefei/Locale-Emulator
- Author: xupefei and contributors
- License: GNU Lesser General Public License v3.0
- Used for: launching games in a Japanese locale. VNexus downloads a
  command-line build from https://github.com/KidiXDev/Locale-Emulator
  (v1.0.0), verifies it by SHA-256 and runs it as a separate process.

Because VNexus loads LunaTranslator's hook library into its own process,
VNexus is distributed under the GNU General Public License v3.0 as well. See
`LICENSE`.
