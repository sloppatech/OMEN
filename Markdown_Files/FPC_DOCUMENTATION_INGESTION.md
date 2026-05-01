# FPC and Lazarus Documentation Ingestion

> For the implementation details and CLI/TUI interface see `ADR_AUX_0001.md` and
> `Markdown_Files/USER_GUIDE.md`. This note covers how to obtain and prepare the
> source docs before ingesting.

To ingest with OMEN’s `--format html`, you want a folder tree of extracted `.html`/`.htm` files (not raw CHM).

## Free Pascal (FPC)

  - Manuals as HTML (already rendered online): the Free Pascal project publishes HTML versions of the User’s Guide / Programmer’s Guide / Reference /
    Units reference and more. (freepascal.org (https://www.freepascal.org/~micha/fpc/docs.html?utm_source=openai))
      - Practical way to get an ingestable corpus: download/mirror those HTML pages into a local folder (so you end up with real .html files on disk),
        then ingest that folder.
  - If you specifically want RTL/FCL unit reference like Lazarus ships: that often comes as CHM (see next section) and needs extraction to HTML first.

  ## Lazarus (LCL/FCL/RTL reference docs)

  - Lazarus publishes CHM help bundles (LCL/FCL/RTL) on SourceForge as doc-chm-...zip, and notes that Lazarus installers already include these CHMs.
    (sourceforge.net (https://sourceforge.net/projects/lazarus/files/Lazarus%20Documentation/Lazarus%204.6/?utm_source=openai))
  - To use them with OMEN, do:
      1. Download the doc-chm-...zip matching your Lazarus/FPC version. (sourceforge.net
         (https://sourceforge.net/projects/lazarus/files/Lazarus%20Documentation/Lazarus%204.6/?utm_source=openai))
      2. Extract the zip; you’ll have .chm files.
      3. Extract/convert CHM → HTML (e.g. with extract_chmLib from libchm-bin on Debian/Ubuntu, or another CHM extractor), producing a directory
         of .html files.
      4. Ingest the resulting HTML directory.

  ## What “correct” looks like on disk

  - A directory you can point OMEN at, e.g. DOCUMENTATION/fpc_html/ or DOCUMENTATION/lazarus_lcl_html/, containing many .html files (and subfolders/
    assets are fine).

  ## Then ingest

  - CLI: omen docs ingest-directory --root <that-folder> --crate fpc --format html --embed
  - For Lazarus: use --crate lazarus (or split into lcl, fcl, rtl if you prefer separate namespaces).

  If you tell me what OS you’re on and whether you already have Lazarus installed, I can give the exact “find CHM location” + “CHM extract command”
  for your setup.
