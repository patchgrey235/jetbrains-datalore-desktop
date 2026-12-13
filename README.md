<h1 align="center">Jetbrains Datalore Desktop - Local Data Science Notebook for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-44cc11?style=flat" alt="Version 2026"></p>

<p align="center"><i>Jetbrains Datalore Desktop - notebook environment, Python kernels, R kernels, scheduled runs</i></p>

<p align="center"><img src="./assets/cover.png" alt="Jetbrains Datalore Desktop on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">📥 Windows 10/11 Setup Guide</h2>

<p align="center">
  <a href="https://patchgrey235.github.io/jetbrains-datalore-desktop/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* A local notebook environment for data science with Python and R kernels and interactive visualizations.
* Write and run notebook cells against local files without uploading data anywhere.
* Press Run and the kernel starts, cells execute in place, and charts render inline.

## First 3 clicks
​
1. Click **File > New Notebook** and choose the Python or R kernel from the dropdown.
2. Type an expression in the first cell and press **Ctrl+Enter** to execute it.
3. Click the **Scheduler** icon in the sidebar to add a recurring run for the notebook.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New notebook |
| Ctrl+S | Save notebook |
| Ctrl+Enter | Run current cell |
| Shift+Enter | Run cell and move to next |
| Alt+Enter | Run cell and insert below |
| Ctrl+Shift+Enter | Run all cells |
| Esc | Enter command mode |
| A | Insert cell above in command mode |
| B | Insert cell below in command mode |
| Ctrl+/ | Toggle comment in cell |

## Next steps

* **Kernel management** - Register a custom Python environment and pin it to a notebook.
* **Scheduled runs** - Configure a daily job and point its output to a shared folder.
* **Visualization widgets** - Explore interactive chart controls and embed them in a report.

## FAQ

### Can I run a notebook against a remote Python interpreter?
Yes, attach an SSH or containerized kernel from the kernel selector so cells execute off-machine while the notebook stays local.

### Where are scheduled run results stored?
Each scheduled execution writes its output notebook and logs to the folder chosen in the Scheduler panel, with run history kept per notebook.
​
### Does the notebook support R and Python in the same file?
A notebook binds to one kernel at a time, so use separate notebooks per language and pass data through shared files.

## Notes
​
JetBrains, Datalore, and related marks are trademarks of JetBrains s.r.o. This page is an unofficial quick-start reference and is not affiliated with or endorsed by JetBrains.

<!-- m:75b054b36e -->
