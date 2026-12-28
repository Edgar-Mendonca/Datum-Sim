# Security

## Reporting a problem

Please report a security problem privately: use **Security › Report a vulnerability** on this repository (GitHub private advisory), or open an issue that only says you have something to report and we will contact you. Do not post details in a public issue.

## What Datum Sim does and does not do

- Models are `.dsim` files (JSON) on your own computer. Results stay in memory until you save them as CSV.
- The only network call is the update check and download from this repository's GitHub Releases. Every download is checked against its SHA-256 checksum before it installs.
- The window can only open links to the Datum repositories and site (`open_url` refuses anything else).
- Model files are treated as untrusted: the reader is tested with thousands of damaged files and must never crash the app; expressions in parameters are evaluated by our own small parser, never as code.
- **A model can carry Python** (a setup script, Python blocks). That Python runs with your rights: it can read and write files and use the network. In the window, a model opened from a file runs none of it until you choose **Trust This Model** in the bar above the diagram, where **Show Code** shows all of it. Until then, Check runs without the setup script and Run, sweeps and analyses refuse. Trust is remembered by the file's SHA-256, so a changed file asks again. New models, the built-in examples and models you saved while trusted are trusted. A study or a bundle whose model has untrusted Python asks the same before it runs.
- **The command line and the Python package run what you give them**, setup scripts and Python blocks included, because you call them on purpose: run only models you trust there.
- A Python block that does not answer within 10 s stops the run, and Stop ends a waiting block at once.
- A To File block writes only inside the model's own folder (a plain name or a subfolder); anything else is refused, and Results › Save as CSV writes anywhere you choose.
- The built-in Python engine for analyses runs only Datum Sim's own code, in a separate process with no window.
- The installer is not code-signed yet (planned for 1.0), so Windows shows a SmartScreen warning on the first install.
