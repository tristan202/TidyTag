// The menus, actions, toolbars and texts of 1.2's mainform.pas. Generated once by tools/mkmenu.py
// (git tag 1.2.0); since 2.0 it is edited by hand.
(function (root, factory) {
  const m = factory();
  if (typeof module === 'object' && module.exports) module.exports = m;
  else root.MENUDATA = m;
})(typeof self !== 'undefined' ? self : this, function () {
  return {
 "actions": {
  "aOpen": {
   "id": "aOpen",
   "text": "Åbn mappe...",
   "hint": "Åbn en mappe",
   "shortcut": "Ctrl+O",
   "icon": "open",
   "phase": 5,
   "check": false
  },
  "aPhone": {
   "id": "aPhone",
   "text": "Åbn mappe på telefon...",
   "hint": "Arbejd på en mappe på en telefon (Android via USB); ændringer sendes automatisk tilbage",
   "shortcut": "",
   "icon": "",
   "phase": 9,
   "check": false
  },
  "aAddPhone": {
   "id": "aAddPhone",
   "text": "Tilføj telefon...",
   "hint": "Find og par en telefon med Pocket Server, så den vises i mappetræet",
   "shortcut": "",
   "icon": "",
   "phase": 9,
   "check": false
  },
  "aRemovePhone": {
   "id": "aRemovePhone",
   "text": "Fjern telefon...",
   "hint": "Fjern den parrede telefon fra TidyTag",
   "shortcut": "",
   "icon": "",
   "phase": 9,
   "check": false
  },
  "aRefresh": {
   "id": "aRefresh",
   "text": "Opdater fillisten",
   "hint": "Læs mappen igen (F5)",
   "shortcut": "F5",
   "icon": "refresh",
   "phase": 1,
   "check": false
  },
  "aEdit": {
   "id": "aEdit",
   "text": "Rediger tag...",
   "hint": "Rediger tag for den markerede fil (Enter)",
   "shortcut": "",
   "icon": "pencil",
   "phase": 3,
   "check": false
  },
  "aMulti": {
   "id": "aMulti",
   "text": "Rediger flere filer...",
   "hint": "Ret felter og cover i alle afkrydsede (eller markerede) filer",
   "shortcut": "Ctrl+E",
   "icon": "tags",
   "phase": 3,
   "check": false
  },
  "aRenameFolder": {
   "id": "aRenameFolder",
   "text": "Omdøb mapper...",
   "hint": "Omdøb mapperne ud fra filernes tags",
   "shortcut": "",
   "icon": "renameFolder",
   "phase": 4,
   "check": false
  },
  "aPlay": {
   "id": "aPlay",
   "text": "Afspil fil",
   "hint": "Afspil den markerede fil",
   "shortcut": "Ctrl+P",
   "icon": "play",
   "phase": 5,
   "check": false
  },
  "aExplorer": {
   "id": "aExplorer",
   "text": "Vis i Stifinder",
   "hint": "Vis i Stifinder",
   "shortcut": "",
   "icon": "open",
   "phase": 5,
   "check": false
  },
  "aExit": {
   "id": "aExit",
   "text": "Afslut",
   "hint": "Afslut",
   "shortcut": "Alt+F4",
   "icon": "exit",
   "phase": 1,
   "check": false
  },
  "aSelAll": {
   "id": "aSelAll",
   "text": "Markér alle",
   "hint": "Markér alle",
   "shortcut": "Ctrl+A",
   "icon": "",
   "phase": 1,
   "check": false
  },
  "aSelNone": {
   "id": "aSelNone",
   "text": "Fjern markering",
   "hint": "Fjern markering",
   "shortcut": "",
   "icon": "",
   "phase": 1,
   "check": false
  },
  "aChkSel": {
   "id": "aChkSel",
   "text": "Afkryds markerede filer\tMellemrum",
   "hint": "Afkryds de markerede filer",
   "shortcut": "",
   "icon": "check",
   "phase": 1,
   "check": false
  },
  "aUnchkSel": {
   "id": "aUnchkSel",
   "text": "Fjern afkrydsning fra markerede filer",
   "hint": "Fjern afkrydsning fra markerede filer",
   "shortcut": "",
   "icon": "",
   "phase": 1,
   "check": false
  },
  "aChkAll": {
   "id": "aChkAll",
   "text": "Afkryds alle filer",
   "hint": "Afkryds alle filer i listen",
   "shortcut": "",
   "icon": "check",
   "phase": 1,
   "check": false
  },
  "aUnchkAll": {
   "id": "aUnchkAll",
   "text": "Fjern alle afkrydsninger",
   "hint": "Fjern alle afkrydsninger",
   "shortcut": "",
   "icon": "x",
   "phase": 1,
   "check": false
  },
  "aInvert": {
   "id": "aInvert",
   "text": "Inverter afkrydsning",
   "hint": "Inverter afkrydsning",
   "shortcut": "",
   "icon": "",
   "phase": 1,
   "check": false
  },
  "aCopy": {
   "id": "aCopy",
   "text": "Kopiér tag",
   "hint": "Kopiér tag fra den markerede fil",
   "shortcut": "Ctrl+Shift+C",
   "icon": "copy",
   "phase": 3,
   "check": false
  },
  "FActPaste": {
   "id": "FActPaste",
   "text": "Indsæt tag",
   "hint": "Indsæt det kopierede tag (undtagen titel og spor) i de afkrydsede/markerede filer",
   "shortcut": "Ctrl+Shift+V",
   "icon": "paste",
   "phase": 3,
   "check": false
  },
  "aMoveUp": {
   "id": "aMoveUp",
   "text": "Flyt fil op",
   "hint": "Flyt de markerede filer et trin op (manuel rækkefølge)",
   "shortcut": "Ctrl+Up",
   "icon": "up",
   "phase": 5,
   "check": false
  },
  "aMoveDown": {
   "id": "aMoveDown",
   "text": "Flyt fil ned",
   "hint": "Flyt de markerede filer et trin ned (manuel rækkefølge)",
   "shortcut": "Ctrl+Down",
   "icon": "down",
   "phase": 5,
   "check": false
  },
  "aExport": {
   "id": "aExport",
   "text": "Eksportér/importér tags...",
   "hint": "Eksportér til CSV/TXT/HTML/XML eller importér fra CSV/XLSX",
   "shortcut": "Ctrl+Shift+X",
   "icon": "export",
   "phase": 8,
   "check": false
  },
  "aFind": {
   "id": "aFind",
   "text": "Find / filtrér...",
   "hint": "Filtrér fillisten",
   "shortcut": "Ctrl+F",
   "icon": "search",
   "phase": 5,
   "check": false
  },
  "FActToolsPanel": {
   "id": "FActToolsPanel",
   "text": "Værktøjspanel",
   "hint": "Vis/skjul værktøjspanelet (F8)",
   "shortcut": "F8",
   "icon": "",
   "phase": 1,
   "check": true
  },
  "FActFolders": {
   "id": "FActFolders",
   "text": "Mappepanel",
   "hint": "Mappepanel",
   "shortcut": "",
   "icon": "",
   "phase": 1,
   "check": true
  },
  "FActAddress": {
   "id": "FActAddress",
   "text": "Adresselinje",
   "hint": "Adresselinje",
   "shortcut": "",
   "icon": "",
   "phase": 1,
   "check": true
  },
  "FActFilter": {
   "id": "FActFilter",
   "text": "Filterlinje",
   "hint": "Filterlinje",
   "shortcut": "",
   "icon": "",
   "phase": 1,
   "check": true
  },
  "FActSubfolders": {
   "id": "FActSubfolders",
   "text": "Søg i undermapper",
   "hint": "Medtag filer i undermapper",
   "shortcut": "",
   "icon": "subfolders",
   "phase": 1,
   "check": true
  },
  "aPlChecked": {
   "id": "aPlChecked",
   "text": "Gem afkrydsede/markerede filer som playliste...",
   "hint": "Gem afkrydsede/markerede filer som playliste...",
   "shortcut": "",
   "icon": "save",
   "phase": 5,
   "check": false
  },
  "aPlAll": {
   "id": "aPlAll",
   "text": "Gem alle filer som playliste...",
   "hint": "Gem alle filer som playliste...",
   "shortcut": "",
   "icon": "save",
   "phase": 5,
   "check": false
  },
  "aTabRename": {
   "id": "aTabRename",
   "text": "Omdøb filer",
   "hint": "Vis fanebladet Omdøb filer",
   "shortcut": "F4",
   "icon": "rename",
   "phase": 1,
   "check": false
  },
  "aTabMulti": {
   "id": "aTabMulti",
   "text": "Multi-fil-tag-editor",
   "hint": "Vis fanebladet Multi-fil-tag-editor",
   "shortcut": "Ctrl+F4",
   "icon": "tags",
   "phase": 1,
   "check": false
  },
  "aTabF2T": {
   "id": "aTabF2T",
   "text": "Tags fra filnavn",
   "hint": "Vis fanebladet Tags fra filnavn",
   "shortcut": "Shift+F4",
   "icon": "f2t",
   "phase": 1,
   "check": false
  },
  "aRenameDlg": {
   "id": "aRenameDlg",
   "text": "Omdøb filer med forhåndsvisning...",
   "hint": "Omdøb filer med forhåndsvisning...",
   "shortcut": "",
   "icon": "rename",
   "phase": 4,
   "check": false
  },
  "aF2TDlg": {
   "id": "aF2TDlg",
   "text": "Tags fra filnavn med forhåndsvisning...",
   "hint": "Tags fra filnavn med forhåndsvisning...",
   "shortcut": "",
   "icon": "f2t",
   "phase": 4,
   "check": false
  },
  "aTracks": {
   "id": "aTracks",
   "text": "Spornumre...",
   "hint": "Formatér eller nummerér spornumre",
   "shortcut": "Ctrl+T",
   "icon": "tracks",
   "phase": 3,
   "check": false
  },
  "aWeb": {
   "id": "aWeb",
   "text": "Web-opslag (MusicBrainz/Discogs)...",
   "hint": "Hent titler, spornumre og cover fra MusicBrainz eller Discogs",
   "shortcut": "Ctrl+W",
   "icon": "cloud",
   "phase": 6,
   "check": false
  },
  "FActUndo": {
   "id": "FActUndo",
   "text": "Fortryd omdøbning",
   "hint": "Giv de senest omdøbte filer/mapper deres gamle navne igen",
   "shortcut": "Ctrl+Z",
   "icon": "undo",
   "phase": 4,
   "check": false
  },
  "FActKeepDate": {
   "id": "FActKeepDate",
   "text": "Bevar filernes dato ved gem",
   "hint": "Bevar filernes dato ved gem",
   "shortcut": "",
   "icon": "",
   "phase": 1,
   "check": true
  },
  "aToken": {
   "id": "aToken",
   "text": "Discogs-token...",
   "hint": "Discogs-token...",
   "shortcut": "",
   "icon": "settings",
   "phase": 6,
   "check": false
  },
  "aKeys": {
   "id": "aKeys",
   "text": "Tastaturgenveje",
   "hint": "Tastaturgenveje",
   "shortcut": "F1",
   "icon": "keyboard",
   "phase": 5,
   "check": false
  },
  "aAbout": {
   "id": "aAbout",
   "text": "Om TidyTag...",
   "hint": "Om TidyTag...",
   "shortcut": "",
   "icon": "info",
   "phase": 5,
   "check": false
  },
  "aUpdate": {
   "id": "aUpdate",
   "text": "Søg efter opdateringer...",
   "hint": "Søg efter en nyere version af TidyTag",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "aUp": {
   "id": "aUp",
   "text": "Op",
   "hint": "Gå en mappe op",
   "shortcut": "Alt+Backspace",
   "icon": "folderUp",
   "phase": 1,
   "check": false
  },
  "aFav": {
   "id": "aFav",
   "text": "Favoritter",
   "hint": "Favoritmapper",
   "shortcut": "",
   "icon": "star",
   "phase": 1,
   "check": false
  },
  "aNewFolder": {
   "id": "aNewFolder",
   "text": "Ny mappe...",
   "hint": "Opret en undermappe i den åbne mappe",
   "shortcut": "",
   "icon": "newFolder",
   "phase": 5,
   "check": false
  },
  "aTreeRefresh": {
   "id": "aTreeRefresh",
   "text": "Opdater mappetræet",
   "hint": "Opdater mappetræet",
   "shortcut": "",
   "icon": "refresh",
   "phase": 1,
   "check": false
  },
  "aCloseFolders": {
   "id": "aCloseFolders",
   "text": "Skjul mappepanelet",
   "hint": "Skjul mappepanelet",
   "shortcut": "",
   "icon": "x",
   "phase": 1,
   "check": false
  },
  "aSwapAT": {
   "id": "aSwapAT",
   "text": "Byt Kunstner ↔ Titel",
   "hint": "Byt Kunstner ↔ Titel",
   "shortcut": "",
   "icon": "",
   "phase": 3,
   "check": false
  },
  "aSwapAA": {
   "id": "aSwapAA",
   "text": "Byt Kunstner ↔ Album",
   "hint": "Byt Kunstner ↔ Album",
   "shortcut": "",
   "icon": "",
   "phase": 3,
   "check": false
  },
  "aSwapLT": {
   "id": "aSwapLT",
   "text": "Byt Album ↔ Titel",
   "hint": "Byt Album ↔ Titel",
   "shortcut": "",
   "icon": "",
   "phase": 3,
   "check": false
  },
  "aSwap": {
   "id": "aSwap",
   "text": "Byt to felter...",
   "hint": "Byt indholdet af to vilkårlige felter i de afkrydsede/markerede filer",
   "shortcut": "",
   "icon": "",
   "phase": 3,
   "check": false
  },
  "aCopyField": {
   "id": "aCopyField",
   "text": "Kopiér felt til felt...",
   "hint": "Kopiér teksten fra ét felt til et andet, fx Kunstner til Albumkunstner",
   "shortcut": "",
   "icon": "copy",
   "phase": 3,
   "check": false
  },
  "aClean": {
   "id": "aClean",
   "text": "Ryd mellemrum i felter",
   "hint": "Fjern mellemrum foran og bagved og dobbelte mellemrum i alle felter",
   "shortcut": "",
   "icon": "",
   "phase": 3,
   "check": false
  },
  "aRemoveTags": {
   "id": "aRemoveTags",
   "text": "Fjern tags...",
   "hint": "Fjern alle tags fra de afkrydsede/markerede filer",
   "shortcut": "Ctrl+Del",
   "icon": "",
   "phase": 3,
   "check": false
  },
  "aCoverIn": {
   "id": "aCoverIn",
   "text": "Læg mappens cover ind i filerne",
   "hint": "Gem folder.jpg/cover.jpg fra hver mappe som forside-cover i mappens filer",
   "shortcut": "",
   "icon": "",
   "phase": 3,
   "check": false
  },
  "aCoverOut": {
   "id": "aCoverOut",
   "text": "Gem filernes cover som folder.jpg",
   "hint": "Gem coveret fra filernes tag som folder.jpg i mapper, der ikke har et",
   "shortcut": "",
   "icon": "save",
   "phase": 3,
   "check": false
  },
  "FActManageActions": {
   "id": "FActManageActions",
   "text": "Administrer handlinger...",
   "hint": "Opret og ret navngivne omdøbninger (filmaske og/eller mappemaske)",
   "shortcut": "",
   "icon": "settings",
   "phase": 4,
   "check": false
  },
  "aWords": {
   "id": "aWords",
   "text": "Ordudskiftninger ved omdøbning...",
   "hint": "Tekst der erstattes, og ord der altid staves ens, når filer og mapper omdøbes",
   "shortcut": "",
   "icon": "settings",
   "phase": 4,
   "check": false
  },
  "NameTools[ntRemoveThe]": {
   "id": "NameTools[ntRemoveThe]",
   "text": "Fjern \"The\" forrest i Kunstner",
   "hint": "Fjern \"The\" forrest i Kunstner",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "NameTools[ntTheToEnd]": {
   "id": "NameTools[ntTheToEnd]",
   "text": "\"The Artist\" → \"Artist, The\"",
   "hint": "\"The Artist\" → \"Artist, The\"",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "NameTools[ntTheToFront]": {
   "id": "NameTools[ntTheToFront]",
   "text": "\"Artist, The\" → \"The Artist\"",
   "hint": "\"Artist, The\" → \"The Artist\"",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "NameTools[ntNameToSurnameFirst]": {
   "id": "NameTools[ntNameToSurnameFirst]",
   "text": "\"Fornavn Efternavn\" → \"Efternavn, Fornavn\"",
   "hint": "\"Fornavn Efternavn\" → \"Efternavn, Fornavn\"",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "NameTools[ntSurnameFirstToName]": {
   "id": "NameTools[ntSurnameFirstToName]",
   "text": "\"Efternavn, Fornavn\" → \"Fornavn Efternavn\"",
   "hint": "\"Efternavn, Fornavn\" → \"Fornavn Efternavn\"",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "aSync": {
   "id": "aSync",
   "text": "Mp3-tag-synkronisering...",
   "hint": "Kopiér felterne mellem ID3v1 og ID3v2 i mp3-filer",
   "shortcut": "",
   "icon": "",
   "phase": 3,
   "check": false
  },
  "aAnalyze": {
   "id": "aAnalyze",
   "text": "Find BPM og toneart...",
   "hint": "Analysér lyden og skriv tempo og toneart i de afkrydsede filer",
   "shortcut": "",
   "icon": "",
   "phase": 7,
   "check": false
  },
  "aConvertKeys": {
   "id": "aConvertKeys",
   "text": "Skriv toneart om til valgt notation...",
   "hint": "Skriv eksisterende toneart (fx 8A eller Am) i den notation, der er valgt under BPM og toneart",
   "shortcut": "",
   "icon": "",
   "phase": 7,
   "check": false
  },
  "aReplayGain": {
   "id": "aReplayGain",
   "text": "Beregn ReplayGain...",
   "hint": "Mål lydstyrken (EBU R128) og skriv ReplayGain-værdier i de afkrydsede filer",
   "shortcut": "",
   "icon": "",
   "phase": 7,
   "check": false
  },
  "aRemoveRG": {
   "id": "aRemoveRG",
   "text": "Fjern ReplayGain...",
   "hint": "Slet ReplayGain-værdierne fra de afkrydsede filer",
   "shortcut": "",
   "icon": "",
   "phase": 7,
   "check": false
  },
  "aRenameManual": {
   "id": "aRenameManual",
   "text": "Omdøb fil...",
   "hint": "Ret navnet på den markerede fil (eller mappen, når mappetræet er aktivt)",
   "shortcut": "F6",
   "icon": "",
   "phase": 4,
   "check": false
  },
  "aProperties": {
   "id": "aProperties",
   "text": "Egenskaber",
   "hint": "Vis Windows-egenskaber for den markerede fil",
   "shortcut": "Alt+Enter",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "aExtM4A": {
   "id": "aExtM4A",
   "text": ".mp4 → .m4a",
   "hint": ".mp4 → .m4a",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "aExtM4B": {
   "id": "aExtM4B",
   "text": ".mp4/.m4a/.m4p → .m4b (lydbog)",
   "hint": ".mp4/.m4a/.m4p → .m4b (lydbog)",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "aExtM4BBack": {
   "id": "aExtM4BBack",
   "text": ".m4b → .m4a",
   "hint": ".m4b → .m4a",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "aExpandFolders": {
   "id": "aExpandFolders",
   "text": "Udvid undermapper",
   "hint": "Udvid undermapper",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "aCollapseFolders": {
   "id": "aCollapseFolders",
   "text": "Fold alle mapper sammen",
   "hint": "Fold alle mapper sammen",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "aPlayFolder": {
   "id": "aPlayFolder",
   "text": "Afspil mappen",
   "hint": "Afspil alle filer i listen som én playliste",
   "shortcut": "Ctrl+Shift+P",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "aQuickPlaylist": {
   "id": "aQuickPlaylist",
   "text": "Gem playliste hurtigt",
   "hint": "Gem de afkrydsede (ellers markerede) filer som playliste uden dialog (navn og mappe fra Indstillinger)",
   "shortcut": "Ctrl+Alt+P",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "aGenres": {
   "id": "aGenres",
   "text": "Genreliste...",
   "hint": "Vælg hvilke standardgenrer der vises, og tilføj dine egne",
   "shortcut": "",
   "icon": "",
   "phase": 10,
   "check": false
  },
  "aDelFolderCover": {
   "id": "aDelFolderCover",
   "text": "Slet mappe-cover i de valgte mapper...",
   "hint": "Læg folder.jpg/cover.jpg/front.jpg (og .png) i papirkurven",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "aResizeFiles": {
   "id": "aResizeFiles",
   "text": "Skalér cover i filerne...",
   "hint": "Gør store billeder i filernes tag mindre (og evt. til JPEG)",
   "shortcut": "",
   "icon": "",
   "phase": 3,
   "check": false
  },
  "aResizeFolders": {
   "id": "aResizeFolders",
   "text": "Skalér mappe-cover...",
   "hint": "Gør store folder.jpg/cover.jpg-billeder mindre (og evt. til JPEG)",
   "shortcut": "",
   "icon": "",
   "phase": 3,
   "check": false
  },
  "aCoverAsFolder": {
   "id": "aCoverAsFolder",
   "text": "Brug filens cover som mappe-cover",
   "hint": "Brug filens cover som mappe-cover",
   "shortcut": "",
   "icon": "save",
   "phase": 3,
   "check": false
  },
  "aSettings": {
   "id": "aSettings",
   "text": "Indstillinger...",
   "hint": "Alle indstillinger samlet ét sted",
   "shortcut": "Ctrl+Alt+O",
   "icon": "settings",
   "phase": 10,
   "check": false
  },
  "FActAutoResize": {
   "id": "FActAutoResize",
   "text": "Skalér store cover ved gem...",
   "hint": "Billeder større end den valgte størrelse gøres mindre, når tags gemmes",
   "shortcut": "",
   "icon": "",
   "phase": 3,
   "check": true
  },
  "aCopyTo": {
   "id": "aCopyTo",
   "text": "Kopiér til mappe...",
   "hint": "Kopiér de afkrydsede/markerede filer til en anden mappe",
   "shortcut": "",
   "icon": "copy",
   "phase": 5,
   "check": false
  },
  "aMoveTo": {
   "id": "aMoveTo",
   "text": "Flyt til mappe...",
   "hint": "Flyt de afkrydsede/markerede filer til en anden mappe",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "FActDeleteFiles": {
   "id": "FActDeleteFiles",
   "text": "Slet filer...",
   "hint": "Læg de afkrydsede/markerede filer i papirkurven (Delete i fillisten)",
   "shortcut": "",
   "icon": "x",
   "phase": 5,
   "check": false
  },
  "aAutoFit": {
   "id": "aAutoFit",
   "text": "Tilpas kolonnebredder",
   "hint": "Gør kolonnerne lige så brede som deres indhold",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": false
  },
  "FActAutoFitAfterScan": {
   "id": "FActAutoFitAfterScan",
   "text": "Tilpas kolonner efter mappeskift",
   "hint": "Tilpas kolonner efter mappeskift",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": true
  },
  "aRandom": {
   "id": "aRandom",
   "text": "Tilfældig rækkefølge",
   "hint": "Bland filerne i listen (fx før nummerering eller en playliste)",
   "shortcut": "",
   "icon": "",
   "phase": 5,
   "check": false
  }
 },
 "menus": [
  {
   "text": "&Filer",
   "items": [
    {
     "ref": "aOpen"
    },
    {
     "ref": "aAddPhone"
    },
    {
     "ref": "aPhone"
    },
    {
     "ref": "aRefresh"
    },
    "-",
    {
     "ref": "aEdit"
    },
    {
     "ref": "aMulti"
    },
    {
     "ref": "aRenameFolder"
    },
    "-",
    {
     "ref": "aPlay"
    },
    {
     "text": "Afspil med",
     "items": [],
     "dynamic": true
    },
    {
     "ref": "aPlayFolder"
    },
    {
     "ref": "aExplorer"
    },
    {
     "ref": "aProperties"
    },
    "-",
    {
     "ref": "aRenameManual"
    },
    {
     "ref": "aCopyTo"
    },
    {
     "ref": "aMoveTo"
    },
    {
     "ref": "FActDeleteFiles"
    },
    "-",
    {
     "text": "Seneste mapper",
     "items": [],
     "dynamic": true
    },
    "-",
    {
     "ref": "aExit"
    }
   ]
  },
  {
   "text": "&Rediger",
   "items": [
    {
     "ref": "aSelAll"
    },
    {
     "ref": "aSelNone"
    },
    "-",
    {
     "ref": "aChkSel"
    },
    {
     "ref": "aUnchkSel"
    },
    {
     "ref": "aChkAll"
    },
    {
     "ref": "aUnchkAll"
    },
    {
     "ref": "aInvert"
    },
    "-",
    {
     "ref": "aCopy"
    },
    {
     "ref": "FActPaste"
    },
    "-",
    {
     "ref": "aMoveUp"
    },
    {
     "ref": "aMoveDown"
    },
    "-",
    {
     "ref": "aFind"
    }
   ]
  },
  {
   "text": "&Vis",
   "items": [
    {
     "ref": "FActToolsPanel"
    },
    {
     "ref": "FActFolders"
    },
    {
     "ref": "FActAddress"
    },
    {
     "ref": "FActFilter"
    },
    "-",
    {
     "ref": "FActSubfolders"
    },
    {
     "ref": "aExpandFolders"
    },
    {
     "ref": "aCollapseFolders"
    },
    "-",
    {
     "ref": "aAutoFit"
    },
    {
     "ref": "FActAutoFitAfterScan"
    },
    {
     "ref": "aRandom"
    },
    "-",
    {
     "ref": "aRefresh"
    }
   ]
  },
  {
   "text": "&Playliste",
   "items": [
    {
     "ref": "aPlChecked"
    },
    {
     "ref": "aPlAll"
    },
    {
     "ref": "aQuickPlaylist"
    }
   ]
  },
  {
   "text": "Vær&ktøjer",
   "items": [
    {
     "ref": "aTabRename"
    },
    {
     "ref": "aTabMulti"
    },
    {
     "ref": "aTabF2T"
    },
    "-",
    {
     "ref": "aRenameDlg"
    },
    {
     "ref": "aF2TDlg"
    },
    {
     "ref": "aRenameFolder"
    },
    {
     "ref": "aTracks"
    },
    {
     "ref": "aWeb"
    },
    {
     "ref": "aExport"
    },
    "-",
    {
     "text": "Tag-værktøjer",
     "items": [
      {
       "ref": "aSwapAT"
      },
      {
       "ref": "aSwapAA"
      },
      {
       "ref": "aSwapLT"
      },
      {
       "ref": "aSwap"
      },
      "-",
      {
       "ref": "aCopyField"
      },
      {
       "ref": "aClean"
      },
      {
       "text": "Kunstner-værktøjer",
       "items": [
        {
         "ref": "NameTools[ntRemoveThe]"
        },
        {
         "ref": "NameTools[ntTheToEnd]"
        },
        {
         "ref": "NameTools[ntTheToFront]"
        },
        {
         "ref": "NameTools[ntNameToSurnameFirst]"
        },
        {
         "ref": "NameTools[ntSurnameFirstToName]"
        }
       ]
      },
      {
       "ref": "aSync"
      },
      "-",
      {
       "ref": "aRemoveTags"
      }
     ]
    },
    {
     "text": "Cover-værktøjer",
     "items": [
      {
       "ref": "aCoverIn"
      },
      {
       "ref": "aCoverOut"
      },
      {
       "ref": "aCoverAsFolder"
      },
      "-",
      {
       "ref": "aResizeFiles"
      },
      {
       "ref": "aResizeFolders"
      },
      "-",
      {
       "ref": "aDelFolderCover"
      }
     ]
    },
    {
     "text": "ReplayGain",
     "items": [
      {
       "ref": "aReplayGain"
      },
      "-",
      {
       "ref": "aRemoveRG"
      }
     ]
    },
    {
     "text": "BPM og toneart",
     "items": [
      {
       "ref": "aAnalyze"
      },
      "-",
      {
       "ref": "aConvertKeys"
      }
     ]
    },
    {
     "text": "Skift filtype",
     "items": [
      {
       "ref": "aExtM4A"
      },
      {
       "ref": "aExtM4B"
      },
      {
       "ref": "aExtM4BBack"
      }
     ]
    },
    {
     "text": "Omdøbningshandlinger",
     "items": [],
     "dynamic": true
    },
    "-",
    {
     "ref": "FActUndo"
    }
   ]
  },
  {
   "text": "&Indstillinger",
   "items": [
    {
     "ref": "aSettings"
    },
    {
     "ref": "aGenres"
    },
    "-",
    {
     "ref": "FActKeepDate"
    },
    {
     "ref": "FActAutoResize"
    },
    {
     "special": "albumArtist"
    },
    {
     "ref": "aWords"
    },
    {
     "ref": "aToken"
    },
    "-",
    {
     "special": "language"
    }
   ]
  },
  {
   "text": "&Hjælp",
   "items": [
    {
     "ref": "aKeys"
    },
    {
     "ref": "aUpdate"
    },
    {
     "ref": "aAbout"
    }
   ]
  }
 ],
 "popup": [
  {
   "ref": "aEdit"
  },
  {
   "ref": "aMulti"
  },
  {
   "ref": "aWeb"
  },
  "-",
  {
   "ref": "aChkSel"
  },
  {
   "ref": "aUnchkSel"
  },
  {
   "ref": "aChkAll"
  },
  {
   "ref": "aUnchkAll"
  },
  {
   "ref": "aInvert"
  },
  "-",
  {
   "ref": "aCopy"
  },
  {
   "ref": "FActPaste"
  },
  "-",
  {
   "ref": "aMoveUp"
  },
  {
   "ref": "aMoveDown"
  },
  "-",
  {
   "ref": "aPlay"
  },
  {
   "text": "Afspil med",
   "items": [],
   "dynamic": true
  },
  {
   "ref": "aExplorer"
  },
  {
   "ref": "aProperties"
  },
  {
   "ref": "aRenameManual"
  },
  "-",
  {
   "ref": "aCopyTo"
  },
  {
   "ref": "aMoveTo"
  },
  {
   "ref": "FActDeleteFiles"
  }
 ],
 "toolbar": [
  {
   "ref": "aOpen"
  },
  {
   "ref": "aRefresh"
  },
  {
   "ref": "aFind"
  },
  "-",
  {
   "ref": "FActSubfolders"
  },
  "-",
  {
   "ref": "aEdit"
  },
  {
   "ref": "aMulti"
  },
  {
   "ref": "aRenameDlg"
  },
  {
   "ref": "aRenameFolder"
  },
  {
   "ref": "aF2TDlg"
  },
  "-",
  {
   "ref": "aCopy"
  },
  {
   "ref": "FActPaste"
  },
  "-",
  {
   "ref": "aPlay"
  },
  {
   "ref": "aMoveUp"
  },
  {
   "ref": "aMoveDown"
  },
  "-",
  {
   "ref": "aTracks"
  },
  {
   "ref": "aWeb"
  },
  {
   "ref": "aExport"
  },
  "-",
  {
   "ref": "aChkAll"
  },
  {
   "ref": "aUnchkAll"
  },
  "-",
  {
   "ref": "FActUndo"
  },
  "-",
  {
   "ref": "aKeys"
  },
  {
   "ref": "aAbout"
  }
 ],
 "folderbar": [
  {
   "ref": "aUp"
  },
  {
   "ref": "aFav"
  },
  {
   "ref": "aNewFolder"
  },
  {
   "ref": "aTreeRefresh"
  },
  {
   "ref": "aCloseFolders"
  }
 ],
 "columns": [
  {
   "caption": "✓",
   "width": 30,
   "kind": "check",
   "field": "",
   "numeric": true
  },
  {
   "caption": "Filnavn",
   "width": 260,
   "kind": "filename",
   "field": "",
   "numeric": false
  },
  {
   "caption": "Kunstner",
   "width": 160,
   "kind": "field",
   "field": "artist",
   "numeric": false
  },
  {
   "caption": "Album",
   "width": 180,
   "kind": "field",
   "field": "album",
   "numeric": false
  },
  {
   "caption": "Titel",
   "width": 220,
   "kind": "field",
   "field": "title",
   "numeric": false
  },
  {
   "caption": "År",
   "width": 70,
   "kind": "field",
   "field": "year",
   "numeric": false
  },
  {
   "caption": "Genre",
   "width": 110,
   "kind": "field",
   "field": "genre",
   "numeric": false
  },
  {
   "caption": "Spor",
   "width": 55,
   "kind": "field",
   "field": "track",
   "numeric": true
  },
  {
   "caption": "Bitrate",
   "width": 60,
   "kind": "bitrate",
   "field": "",
   "numeric": true
  },
  {
   "caption": "Tid",
   "width": 60,
   "kind": "duration",
   "field": "",
   "numeric": true
  },
  {
   "caption": "Cover",
   "width": 50,
   "kind": "cover",
   "field": "",
   "numeric": false
  },
  {
   "caption": "Disc",
   "width": 45,
   "kind": "field",
   "field": "disc",
   "numeric": true
  },
  {
   "caption": "Albumkunstner",
   "width": 140,
   "kind": "field",
   "field": "albumArtist",
   "numeric": false
  },
  {
   "caption": "Komponist",
   "width": 120,
   "kind": "field",
   "field": "composer",
   "numeric": false
  },
  {
   "caption": "Kommentar",
   "width": 160,
   "kind": "field",
   "field": "comment",
   "numeric": false
  },
  {
   "caption": "BPM",
   "width": 45,
   "kind": "field",
   "field": "bpm",
   "numeric": true
  },
  {
   "caption": "Samplerate",
   "width": 75,
   "kind": "samplerate",
   "field": "",
   "numeric": true
  },
  {
   "caption": "Codec",
   "width": 70,
   "kind": "codec",
   "field": "",
   "numeric": false
  },
  {
   "caption": "Tag-typer",
   "width": 120,
   "kind": "tagtypes",
   "field": "",
   "numeric": false
  },
  {
   "caption": "Størrelse",
   "width": 75,
   "kind": "size",
   "field": "",
   "numeric": true
  },
  {
   "caption": "Pladeselskab",
   "width": 140,
   "kind": "field",
   "field": "publisher",
   "numeric": false
  },
  {
   "caption": "Katalognr.",
   "width": 90,
   "kind": "field",
   "field": "catalogNo",
   "numeric": false
  },
  {
   "caption": "Gruppering",
   "width": 110,
   "kind": "field",
   "field": "grouping",
   "numeric": false
  },
  {
   "caption": "Dirigent",
   "width": 120,
   "kind": "field",
   "field": "conductor",
   "numeric": false
  },
  {
   "caption": "ReplayGain spor",
   "width": 100,
   "kind": "field",
   "field": "rgTrackGain",
   "numeric": false
  },
  {
   "caption": "ReplayGain album",
   "width": 100,
   "kind": "field",
   "field": "rgAlbumGain",
   "numeric": false
  },
  {
   "caption": "Mappe",
   "width": 300,
   "kind": "folder",
   "field": "",
   "numeric": false
  }
 ],
 "fieldCaptions": {
  "title": "Titel",
  "artist": "Kunstner",
  "album": "Album",
  "year": "År",
  "track": "Spor",
  "disc": "Disc",
  "genre": "Genre",
  "comment": "Kommentar",
  "albumArtist": "Albumkunstner",
  "composer": "Komponist",
  "bpm": "BPM",
  "lyrics": "Sangtekst",
  "conductor": "Dirigent",
  "lyricist": "Tekstforfatter",
  "origArtist": "Oprindelig kunstner",
  "remixer": "Remixet af",
  "publisher": "Pladeselskab",
  "catalogNo": "Katalognr.",
  "isrc": "ISRC",
  "copyright": "Copyright",
  "encodedBy": "Kodet af",
  "url": "URL",
  "grouping": "Gruppering",
  "subtitle": "Undertitel",
  "mood": "Stemning",
  "initialKey": "Toneart",
  "sortTitle": "Sortér titel",
  "sortArtist": "Sortér kunstner",
  "sortAlbumArtist": "Sortér albumkunstner",
  "sortAlbum": "Sortér album",
  "sortComposer": "Sortér komponist",
  "compilation": "Del af opsamling",
  "podcast": "Podcast",
  "rgTrackGain": "ReplayGain spor",
  "rgTrackPeak": "ReplayGain spor-peak",
  "rgAlbumGain": "ReplayGain album",
  "rgAlbumPeak": "ReplayGain album-peak"
 },
 "renameVars": [
  "%1|Kunstner",
  "%2|Titel",
  "%3|Album",
  "%4|År",
  "%5|Genre",
  "%6|Spor",
  "%#|Disc",
  "%7|Filnavn",
  "%8|Filnummer",
  "%9|Kommentar",
  "%0|Bitrate",
  "%b|BPM",
  "%t|Spilletid",
  "%aa|Albumkunstner",
  "%cp|Komponist",
  "%co|Dirigent",
  "%lb|Pladeselskab",
  "%cat|Katalognr.",
  "%grp|Gruppering",
  "%rb|Remixet af",
  "%md|Stemning",
  "%key|Toneart",
  "%ext|Filtype",
  "%khz|Samplerate",
  "%rt|Udgivelsesdato (hele datoen)",
  "%dbit|Bitdybde",
  "%enc|Kodet af",
  "%rnd|Tilfældigt tal (4 cifre)",
  "-|",
  " - |\" - \" (bindestreg)",
  "\\|\\ (ny mappe)",
  "%6 - %1 - %2|Eksempel: spor - kunstner - titel",
  "%1\\%3\\%6 - %2|Eksempel: mapper pr. kunstner og album"
 ],
 "f2tVars": [
  "%1|Kunstner",
  "%2|Titel",
  "%3|Album",
  "%4|År",
  "%5|Genre",
  "%6|Spor",
  "%#|Disc",
  "%9|Kommentar",
  "%b|BPM",
  "%aa|Albumkunstner",
  "%cp|Komponist",
  "%co|Dirigent",
  "%lb|Pladeselskab",
  "%d|Spring over",
  "-|",
  " - |\" - \" (bindestreg)",
  "\\|\\ (mappeniveau)",
  "%6 - %1 - %2|Eksempel: spor - kunstner - titel"
 ],
 "tagTypes": [
  "",
  "ID3v2",
  "ID3v1",
  "APE",
  "Vorbis",
  "MP4",
  "ASF",
  "RIFF INFO",
  "-"
 ],
 "rs": {
  "rsOpdatering": "Opdatering",
  "rsNyVersionInstaller": "TidyTag %s er klar (du har %s).\n\n%s\n\nInstallér nu? TidyTag lukker og starter igen bagefter.",
  "rsNyVersionHent": "TidyTag %s er klar (du har %s).\n\n%s\n\nDenne udgave (portable zip) opdateres ved at hente den nye zip-fil. Åbn download-siden?",
  "rsNyesteVersion": "Du har den nyeste version (%s).",
  "rsOpdateringFejl": "Kunne ikke søge efter eller installere opdateringen:\n%s",
  "rsHenterOpdatering": "Henter opdatering... %d%%",
  "rsSoegOpdateringerVedStart": "Søg efter opdateringer, når TidyTag starter",
  "rsBekraeftFlereFiler": "Spørg, før tags eller navne ændres i flere filer",
  "rsAfkrydsAlleIngen": "Afkryds alle eller ingen",
  "rsFjernTelefon": "Fjern telefon",
  "rsFjernTelefonSpm": "Fjern %s fra TidyTag? Den skal parres igen for at kunne bruges.",
  "rsAlleFilerIListenD": "Alle filer i listen (%d)",
  "rsVaelgMindstEnKolonne": "Vælg mindst én kolonne.",
  "rsEksportenMislykkedes": "Eksporten mislykkedes:",
  "rsDFilerEksporteretTilS": "%d filer eksporteret til\n%s",
  "rsFilenKunneIkkeLaeses": "Filen kunne ikke læses: ",
  "rsTom": "(tom)",
  "rsDFilerGemtDFejl": "%d filer gemt   ·   %d fejl",
  "rsDAendresDUaendretD": "%d ændres   ·   %d uændret   ·   %d kan ikke gemmes",
  "rsImporterTags": "Importér tags",
  "rsSkrivDeImporteredeVaerdierI": "Skriv de importerede værdier i %d filer?",
  "rsSkriverS": "Skriver %s...",
  "rsCsvTilExcelSemikolon": "CSV til Excel (semikolon)",
  "rsCsvKomma": "CSV (komma)",
  "rsTekstTabulator": "Tekst (tabulator)",
  "rsAendres": "Ændres",
  "rsUaendret": "Uændret",
  "rsIngenFilPasser": "Ingen fil passer",
  "rsFlereFilerPasser": "Flere filer passer",
  "rsFiltypenKanIkkeGemmes": "Filtypen kan ikke gemmes",
  "rsGemt": "Gemt",
  "rsFejl": "Fejl: ",
  "rsFilnavn": "%7|Filnavn",
  "rsSti": "Sti",
  "rsMappe": "Mappe",
  "rsVarighed": "Varighed",
  "rsBitrate": "%0|Bitrate",
  "rsSamplerate": "Samplerate",
  "rsCodec": "Codec",
  "rsStoerrelseByte": "Størrelse (byte)",
  "rsCover": "Cover",
  "rsJa": "Ja",
  "rsNej": "Nej",
  "rsRegnearketHarIntetFoersteArk": "Regnearket har intet første ark (xl/worksheets/sheet1.xml)",
  "rsDetGamleXlsFormatUnderstoettes": "Det gamle .xls-format understøttes ikke. Gem regnearket som .xlsx eller .csv.",
  "rsFilenHarIngenDataraekker": "Filen har ingen datarækker.",
  "rsDerManglerEnKolonneSti": "Der mangler en kolonne \"Sti\" eller \"Filnavn\" til at finde filerne.",
  "rsIngenKolonneoverskrifterSvarerTilTag": "Ingen kolonneoverskrifter svarer til tag-felter (fx \"Titel\", \"Kunstner\", \"Album\").",
  "rsFelter": "Felter: ",
  "rsFilerFindesViaSti": ".  Filer findes via \"Sti\".",
  "rsFilerFindesViaFilnavn": ".  Filer findes via \"Filnavn\".",
  "rsWebOpslagDFiler": "Web-opslag - %d filer",
  "rsSkrivKunstnerOgAlbumOg": "Skriv kunstner og album - eller kunstner og sang for at finde albummet - og tryk Søg.",
  "rsDiscogsKraeverEtPersonligtToken": "Discogs kræver et personligt token til søgning - tryk \"Discogs-token...\".",
  "rsTrykSoeg": "Tryk Søg.",
  "rsLavEtPersonligtTokenPaa": "Lav et personligt token på discogs.com: Settings > Developers > Generate new token.\nIndsæt det her (det gemmes kun på denne computer, i TidyTags indstillingsfil):",
  "rsDiscogsTokenFjernet": "Discogs-token fjernet",
  "rsDiscogsTokenGemtTrykSoeg": "Discogs-token gemt. Tryk Søg.",
  "rsSoegerPaa": "Søger på ",
  "rsIngenUdgivelserFundetProevMed": "Ingen udgivelser fundet. Prøv med færre ord eller en anden stavemåde.",
  "rsDUdgivelserFundetPaaS": "%d udgivelser fundet på %s. Vælg den rigtige (dato, format og katalognummer hjælper).",
  "rsHenterSporliste": "Henter sporliste...",
  "rsFilerneErParretEfterDeres": "Filerne er parret efter deres spornumre. Henter cover...",
  "rsFilerneErParretEfterTitler": "Filerne er parret efter deres titler. Henter cover...",
  "rsFilenErParretMedSangen": "Filen er parret med sangen fra søgningen. Henter cover...",
  "rsFilerneErParretIListens": "Filerne er parret i listens rækkefølge - ret med Op/Ned. Henter cover...",
  "rsHenterCover": " Henter cover...",
  "rsIntetCoverFundet": "Intet cover fundet",
  "rsCoverDxDDKb": "Cover: %dx%d, %d KB",
  "rsIntetSporFilenAendresIkke": "(intet spor - filen ændres ikke)",
  "rsVaelgHvadDerSkalSkrives": "Vælg, hvad der skal skrives.",
  "rsSkrivTags": "Skriv tags",
  "rsSkrivOplysningerFraSI": "Skriv oplysninger fra \"%s\" i %d filer?",
  "rsSkriver": "Skriver ",
  "rsFindesAlleredeIkkeOverskrevet": " findes allerede - ikke overskrevet",
  "rsGemtIDFilerD": "Gemt i %d filer   ·   %d sprunget over (filtypen kan ikke gemmes endnu)   ·   %d fejl",
  "rsCoverGemtIDMapper": "Cover gemt i %d mapper",
  "rsBemaerk": "Bemærk",
  "rsWebOpslagBatch": "Web-opslag %d af %d - %d filer",
  "rsSpringOver": "Spring over",
  "rsStop": "Stop",
  "rsKunneIkkeStarteNetvaerksforbindelsenFejl": "Kunne ikke starte netværksforbindelsen (fejl %d)",
  "rsIngenForbindelseTilSFejl": "Ingen forbindelse til %s (fejl %d). Tjek internetforbindelsen.",
  "rsForbindelsenBlevAfbrudtFejlD": "Forbindelsen blev afbrudt (fejl %d)",
  "rsWebOpslagUnderstoettesKunPaa": "Web-opslag understøttes kun på Windows i denne version",
  "rsMusicbrainzHarTravltLigeNu": "MusicBrainz har travlt lige nu (503). Prøv igen om et øjeblik.",
  "rsMusicbrainzKenderIkkeDenneUdgivelse": "MusicBrainz kender ikke denne udgivelse",
  "rsMusicbrainzSvaredeMedFejlD": "MusicBrainz svarede med fejl %d",
  "rsBlandet": "Blandet",
  "rsUventetSvarFraMusicbrainz": "Uventet svar fra MusicBrainz",
  "rsSkrivKunstnerOgEllerAlbum": "Skriv kunstner og/eller album",
  "rsSkrivSangensTitel": "Skriv sangens titel",
  "rsDiscogsForMangeForespoergslerVent": "Discogs: for mange forespørgsler - vent et minut og prøv igen.",
  "rsDiscogsAfvisteDitTokenTjek": "Discogs afviste dit token. Tjek det under \"Discogs-token...\".",
  "rsDiscogsKenderIkkeDenneUdgivelse": "Discogs kender ikke denne udgivelse",
  "rsDiscogsSvaredeMedFejlD": "Discogs svarede med fejl %d",
  "rsUventetSvarFraDiscogs": "Uventet svar fra Discogs",
  "rsSoegningPaaDiscogsKraeverEt": "Søgning på Discogs kræver et personligt token. Tryk \"Discogs-token...\" og indsæt det token, du kan lave på discogs.com under Settings > Developers.",
  "rsWebOpslagTitel": "Web-opslag",
  "rsAlbumEllerLoeseSange": "Er filerne et album eller løse sange?",
  "rsOpslagPrAlbum": "Album - ét opslag pr. album (filer i samme mappe med samme albumnavn)",
  "rsOpslagPrFil": "Løse sange - ét opslag pr. fil (albummet findes ud fra kunstner og titel)",
  "rsOpslagHjaelp": "Opslagene vises ét ad gangen og søger selv. Når du trykker \"Skriv tags\", går den videre til det næste; \"Spring over\" springer det over, og \"Stop\" afslutter.",
  "rsGenrelisteTitel": "Genreliste",
  "rsStandardgenrer": "Standardgenrer (fjern fluebenet for at skjule en genre):",
  "rsEgneGenrer": "Egne genrer (én pr. linje):",
  "rsReplayGain": "ReplayGain",
  "rsBpmOgToneart": "BPM og toneart",
  "rsParTelefon": "Tilføj telefon",
  "rsFundneTelefoner": "Telefoner med Pocket Server på dit Wi-Fi:",
  "rsParringskode": "Parringskode (vises i appen på telefonen):",
  "rsFindBpm": "Find BPM (tempo)",
  "rsTempointerval": "Tempointerval:",
  "rsDecimaler": "Decimaler:",
  "rsHeleTal": "Hele tal (128)",
  "rsEnDecimal": "1 decimal (128.0)",
  "rsToDecimaler": "2 decimaler (128.00)",
  "rsFindToneart": "Find toneart",
  "rsNotation": "Skrives som:",
  "rsNotationMusikalsk": "Musikalsk (Am, F#)",
  "rsNotationCamelot": "Camelot (8A, 2B)",
  "rsNotationOpenKey": "Open Key (1m, 7d)",
  "rsAnalyseSpringOver": "Spring felter over, der allerede har en værdi",
  "rsAnalyseHjaelp": "Tempoet søges inden for intervallet, som er én oktav, så halvt eller dobbelt tempo undgås: 85-170 passer til det meste, 100-200 til drum && bass, 70-140 til hiphop og ballader. Numre, hvor tempoet skifter undervejs, nævnes bagefter. Toneart findes ud fra hele nummeret.",
  "rsRGSporOgAlbum": "Beregn sporgain og albumgain",
  "rsRGKunSpor": "Beregn kun sporgain",
  "rsRGSpringOver": "Spring filer over, der allerede har ReplayGain (for album: hele albummet)",
  "rsRGHjaelp": "ReplayGain 2.0 (EBU R128, -18 LUFS). Albumgain beregnes for filerne i samme mappe med samme albumnavn, så de beholder deres indbyrdes styrke. Lyden ændres ikke; afspilleren bruger værdierne. MP3, M4A, WMA og FLAC afkodes af Windows; Ogg, Opus, APE, WavPack, Musepack og OptimFROG kræver, at Windows har en codec til dem.",
  "rsRGMaaler": "Måler lydstyrke: %d af %d filer",
  "rsRGAfbryd": "Afbryd",
  "rsFra": "Fra:",
  "rsTil": "Til:",
  "rsOrdudskiftninger": "Ordudskiftninger ved omdøbning",
  "rsErstatTekst": "Erstat tekst (skelner mellem store og små bogstaver; mellemrum tæller med):",
  "rsErstat": "Erstat",
  "rsMed": "Med",
  "rsFasteOrd": "Ord der altid skrives sådan (hele ord, et pr. linje, fx AC/DC eller ABBA):",
  "rsOrdHjaelp": "Bruges af alle omdøbninger efter versalskift. Faste ord først, så udskiftninger.",
  "rsOmdoebningshandlinger": "Omdøbningshandlinger",
  "rsHandlinger": "Handlinger:",
  "rsNavn": "Navn:",
  "rsFilnavnsmaske": "Filnavnsmaske:",
  "rsMappemaske": "Mappemaske (omdøber mapperne bagefter):",
  "rsTilfoej": "Tilføj",
  "rsFjern": "Fjern",
  "rsNyHandling": "Ny handling",
  "rsHandlingHjaelp": "En handling omdøber de afkrydsede (eller markerede) filer med filnavnsmasken og derefter deres mapper med mappemasken. Versaler og ordudskiftninger følger indstillingerne i fanebladet Omdøb filer. Handlingerne findes i menuen Værktøjer.",
  "rsGivHandlingenEtNavn": "Giv handlingen et navn og mindst én maske.",
  "rsMpTagSynkronisering": "Mp3-tag-synkronisering",
  "rsRetning": "Retning",
  "rsIdV1TilIdV2": "Kopiér fra ID3v1 til ID3v2",
  "rsIdV2TilIdV1": "Kopiér fra ID3v2 til ID3v1 (opretter ID3v1 om nødvendigt)",
  "rsHvisTagFindes": "Hvis måltagget allerede findes",
  "rsSkrivIkke": "Skriv ikke tagget",
  "rsKunTommeFelter": "Udfyld kun tomme felter",
  "rsOverskrivFelter": "Overskriv felterne",
  "rsSyncHjaelp": "Felter: titel, kunstner, album, år, kommentar, spor og genre. ID3v1 kan kun rumme 30 tegn pr. felt og kun vesteuropæiske bogstaver.",
  "rsAlle": "Alle",
  "rsMaskeEditor": "Maske-editor",
  "rsMaske": "Maske:",
  "rsEksempelColon": "Eksempel:",
  "rsVariabler": "Variabler (klik for at indsætte)",
  "rsGemteMasker": "Gemte masker (dobbeltklik for at bruge)",
  "rsGemMasken": "Gem masken",
  "rsStoersteSide": "Største side (pixel):",
  "rsJpegKvalitet": "JPEG-kvalitet (1-100):",
  "rsKonverterPngTilJpeg": "Konvertér PNG til JPEG",
  "rsSkaleringHjaelp": "Billeder, der allerede er mindre, ændres ikke (undtagen ved konvertering til JPEG).",
  "rsIngen": "Ingen",
  "rsFormaterEksisterendeSpornumre": "Formatér eksisterende spornumre",
  "rsNummererIListensRaekkefoelge": "Nummerér i listens rækkefølge",
  "rsFiltypenKanIkkeGemmesEndnu": "Filtypen kan ikke gemmes endnu",
  "rsGemSpornumre": "Gem spornumre",
  "rsGemNyeSpornumreID": "Gem nye spornumre i %d filer?",
  "rsGemmerDAfDS": "Gemmer %d af %d: %s",
  "rsIngenTags": "ingen",
  "rsSorteringsfelterBestemmerHvordanAfspillereSorterer": "Sorteringsfelter bestemmer, hvordan afspillere sorterer, fx \"Beatles, The\" eller \"Nielsen, Carl\", uden at ændre det viste navn.",
  "rsRGEditorHjaelp": "Beregnes med Værktøjer > ReplayGain. Gain skrives som \"-6.52 dB\", peak som \"0.988553\".",
  "rsRedigerTagDAfD": "Rediger tag (%d af %d) - %s",
  "rsFejlVedLaesning": "Fejl ved læsning: ",
  "rsSSDKbitS": "%s  ·  %s  ·  %d kbit/s  ·  %d Hz  ·  %d kanaler  ·  Tags: %s",
  "rsKanIkkeGemmeDenneFiltype": "   (kan ikke gemme denne filtype endnu)",
  "rsIntetBillede": "Intet billede",
  "rsBilledeDAfDS": "Billede %d af %d  ·  %s  ·  %s",
  "rsDxD": "  ·  %dx%d",
  "rsDKb": "  (%d KB)",
  "rsGem": "Gem",
  "rsGem2": "Gem",
  "rsKunneIkkeGemme": "Kunne ikke gemme",
  "rsTagsBlevIkkeGemtI": "Tags blev ikke gemt i",
  "rsGemAendringer": "Gem ændringer?",
  "rsDerErAendringerSomIkke": "Der er ændringer, som ikke er gemt. Vil du gemme dem?",
  "rsKunJpegOgPngBilleder": "Kun JPEG- og PNG-billeder kan bruges som cover.",
  "rsPngBilledePng": "PNG-billede|*.png",
  "rsJpegBilledeJpg": "JPEG-billede|*.jpg",
  "rsForskelligeVaerdier": "(forskellige værdier)",
  "rsRedigerFlereFiler": "Rediger flere filer...",
  "rsAendringerneGemmesIDFiler": "Ændringerne gemmes i %d filer. Kun felter med flueben ændres; et tomt felt med flueben bliver ryddet.",
  "rsGemIDFiler": "Gem i %d filer?",
  "rsSaetFluebenForAtGemme": "Sæt flueben for at gemme dette felt",
  "rsSaetFluebenVedDeFelter": "Sæt flueben ved de felter, der skal gemmes.",
  "rsRydFelter": "Ryd felter",
  "rsFelterneSErTommeOg": "Felterne %s er tomme og bliver ryddet i %d filer. Fortsæt?",
  "rsGemAendringerneIDFiler": "Gem ændringerne i %d filer?",
  "rsAnnuller": "Annuller",
  "rsAfbrudt": "Afbrudt.  ",
  "rsNogleFilerBlevIkkeGemt": "Nogle filer blev ikke gemt",
  "rsLuk": "Luk",
  "rsHvertOrdMedStort": "Hvert Ord Med Stort",
  "rsFoersteBogstavStort": "Første bogstav stort",
  "rsSmaaBogstaver": "små bogstaver",
  "rsStoreBogstaver": "STORE BOGSTAVER",
  "rsOmdoebes": "Omdøbes",
  "rsManglerFelt": "Mangler felt",
  "rsFindesAllerede": "Findes allerede",
  "rsSammeNavnSomEnAnden": "Samme navn som en anden fil",
  "rsUgyldigtNavn": "Navnet må ikke være tomt eller indeholde \\ / : * ? \" < > |",
  "rsOmdoebt": "Omdøbt",
  "FolderVariablesHelp": "%1 Kunstner   %3 Album   %4 År   %5 Genre   %# Disc   %aa Albumkunstner   %cp Komponist\n%f Nuværende mappenavn.  Kun værdier, der er ens for alle filer i mappen, kan bruges\n(er kunstnerne forskellige, bruges albumkunstneren).\nBrug \\ for undermapper, fx  %1\\%4 - %3",
  "RenameVariablesHelp": "%1 Kunstner   %2 Titel   %3 Album   %4 År   %5 Genre   %6 Spor   %# Disc\n%7 Filnavn   %8 Filnummer   %9 Kommentar   %0 Bitrate   %b BPM   %t Spilletid\n%aa Albumkunstner   %cp Komponist   %co Dirigent   %lb Pladeselskab   %cat Katalognr.\n%grp Gruppering   %rb Remixet af   %md Stemning   %key Toneart   %ext Filtype   %khz Samplerate\nBrug \\ for at lave mapper, fx  %1\\%3\\%6 - %2",
  "rsForskellige": " (forskellige)",
  "rsIndeholderEnAndenValgtMappe": "indeholder en anden valgt mappe",
  "rsKanIkkeFlyttesIndI": "kan ikke flyttes ind i sig selv",
  "rsStienErForLang": "stien er for lang",
  "rsKunneIkkeOpretteMappen": "kunne ikke oprette mappen ",
  "rsFindesIkkeLaengere": ": findes ikke længere",
  "rsDerLiggerAlleredeEnFil": ": der ligger allerede en fil med det navn",
  "FileToTagVariablesHelp": "%1 Kunstner   %2 Titel   %3 Album   %4 År   %5 Genre   %6 Spor   %# Disc\n%9 Kommentar   %b BPM   %aa Albumkunstner   %cp Komponist   %co Dirigent   %lb Pladeselskab\n%d Spring over\nFiltypen fjernes automatisk. Brug \\ for mappenavne, fx  %1\\%3\\%6 - %2",
  "rsOmdoebMapperUdFraTags": "Omdøb mapper ud fra tags",
  "rsNuvaerendeMappe": "Nuværende mappe",
  "rsNyMappe": "\\|\\ (ny mappe)",
  "rsOmdoebMapper": "Omdøb mapper...",
  "rsSDMapper": "%s - %d mapper",
  "rsAlleFilerIListenD2": "Alle filer i listen (%d)",
  "rsDOmdoebesDUaendretD": "%d omdøbes   ·   %d uændret   ·   %d springes over",
  "rsDOmdoebtDFejlKan": "%d omdøbt   ·   %d fejl   ·   kan fortrydes fra hovedvinduet",
  "rsOmdoebDMapper": "Omdøb %d mapper?",
  "rsOmdoebFiler": "Omdøb filer",
  "rsOmdoebDFiler": "Omdøb %d filer?",
  "rsKlar": "Klar",
  "rsPasserIkkeTilMasken": "Passer ikke til masken",
  "rsFil": "Fil",
  "rsStatus": "Status",
  "rsDKlarDUaendretD": "%d klar   ·   %d uændret   ·   %d passer ikke   ·   %d kan ikke gemmes",
  "rsSkrivTagsIDFiler": "Skriv tags i %d filer?",
  "rsSkriverDAfDS": "Skriver %d af %d: %s",
  "rsAabnITidyTag": "Åbn i TidyTag",
  "rsStifinderMenu": "Vis \"Åbn i TidyTag\" i Stifinderens højrekliksmenu",
  "rsStifinderMenuFejl": "Stifinder-menuen kunne ikke ændres: %s",
  "rsWebBatchOversigt": "%d filer i %d mappe(r); %d har et albumnavn (%d forskellige).",
  "rsWebBatchResultat": "Web-opslag: %d gemt, %d sprunget over af %d",
  "rsOmdoebFilManuelt": "Omdøb fil...",
  "rsOmdoebFilManueltHint": "Ret navnet på den markerede fil (eller mappen, når mappetræet er aktivt)",
  "rsOmdoebFilTitel": "Omdøb fil (%d af %d)",
  "rsNytNavn": "Nyt navn:",
  "rsForrige": "< Forrige",
  "rsNaeste": "Næste >",
  "rsKunneIkkeOmdoebe": "Kunne ikke omdøbe",
  "rsManuelOmdoebning": "manuel omdøbning",
  "rsOmdoebMappeTitel": "Omdøb mappe",
  "rsEgenskaber": "Egenskaber",
  "rsEgenskaberHint": "Vis Windows-egenskaber for den markerede fil",
  "rsSkiftFiltype": "Skift filtype",
  "rsMp4TilM4a": ".mp4 → .m4a",
  "rsTilM4b": ".mp4/.m4a/.m4p → .m4b (lydbog)",
  "rsM4bTilM4a": ".m4b → .m4a",
  "rsIngenFilerMedFiltypen": "Ingen af filerne har den filtype.",
  "rsFiltypeSkiftet": "Filtype skiftet for %d filer",
  "rsFiltypeFindes": "%s: findes allerede",
  "rsUdvidUndermapper": "Udvid undermapper",
  "rsFoldMapperSammen": "Fold alle mapper sammen",
  "rsAfspilMappen": "Afspil mappen",
  "rsAfspilMappenHint": "Afspil alle filer i listen som én playliste",
  "rsSenesteMapper": "Seneste mapper",
  "rsGemPlaylisteHurtigt": "Gem playliste hurtigt",
  "rsGemPlaylisteHurtigtHint": "Gem de afkrydsede (ellers markerede) filer som playliste uden dialog (navn og mappe fra Indstillinger)",
  "rsPlaylisteFindesOverskriv": "%s findes allerede. Overskriv?",
  "rsGenreliste": "Genreliste...",
  "rsGenrelisteHint": "Vælg hvilke standardgenrer der vises, og tilføj dine egne",
  "rsMarkerLavBitrate": "Vis lav bitrate med rødt",
  "rsGraenseKbit": "Grænse (kbit/s):",
  "rsMarkerUdenID3v1": "Vis MP3-filer uden ID3v1 med orange filnavn",
  "rsSkjulFiltypenavne": "Skjul filtypenavne",
  "rsGitterlinjer": "Gitterlinjer",
  "rsSkriftstoerrelse": "Skriftstørrelse (0 = standard):",
  "rsStartmappe": "Startmappe",
  "rsSidsteMappe": "Den sidste mappe",
  "rsFastMappe": "Fast mappe:",
  "rsID3Unicode": "ID3v2.3: gem altid tekst som Unicode (UTF-16)",
  "rsAfspillereFane": "Afspillere",
  "rsAfspillereHjaelp": "Ét program pr. linje: filtype=program, fx  flac=C:\\Program Files\\foobar2000\\foobar2000.exe\n\"*\" gælder alle andre filtyper, m3u8 bruges til \"Afspil mappen\". Uden linje bruges Windows' standardprogram.",
  "rsPlaylisterFane": "Playlister",
  "rsSkrivExtinf": "Skriv #EXTINF-linjer (spilletid og titel)",
  "rsExtinfTekst": "Titel i #EXTINF:",
  "rsFuldeStier": "Fulde stier (ellers relative til playlisten)",
  "rsPlaylisteMappe": "Playliste-mappe (tom = filernes mappe):",
  "rsHurtigGemNavn": "Filnavn ved hurtig gem:",
  "rsPlaylisteVarHjaelp": "Masker som ved omdøbning, fx %1 - %2; %f er mappens navn.",
  "rsBpmOgToneartMenu": "BPM og toneart",
  "rsAfspilMed": "Afspil med",
  "rsAabnTelefon": "Åbn mappe på telefon...",
  "rsKunPaaPc": "Det kan kun bruges på filer på pc'en, ikke på telefonen.",
  "rsTilfoejTelefon": "Tilføj telefon...",
  "rsTilfoejTelefonHint": "Find og par en telefon med Pocket Server, så den vises i mappetræet",
  "rsIngenTelefonFundet": "Ingen telefon svarede. Start Pocket Server på telefonen, tænd den, og sørg for at telefonen og pc'en er på samme Wi-Fi.",
  "rsForkertKode": "Koden passede ikke, eller parringen er lukket på telefonen. Tryk Tilføj pc i Pocket Server, og prøv igen med koden, den viser.",
  "rsAabnTelefonHint": "Arbejd på en mappe på en telefon (Android via USB); ændringer sendes automatisk tilbage",
  "rsVaelgTelefonmappe": "Vælg en mappe på telefonen",
  "rsTelefon": "Telefon",
  "rsHenterFraTelefon": "Henter fra telefonen...",
  "rsSendtTilTelefon": "Sendt til telefonen: %d",
  "rsTelefonFejl": "Kunne ikke sende til telefonen: %s",
  "rsLukMedTelefonFejl": "Nogle ændringer kunne ikke sendes til telefonen:\n%s\nDe ligger stadig i arbejdskopien og sendes, næste gang mappen åbnes fra telefonen. Luk alligevel?",
  "rsTidyTagAfspiller": "TidyTag (indbygget afspiller)",
  "rsWindowsStandard": "Windows-standardprogram",
  "rsVaelgProgram": "Vælg program...",
  "rsProgrammer": "Programmer",
  "rsPlForrige": "Forrige",
  "rsAfspilPause": "Afspil / pause",
  "rsPlNaeste": "Næste",
  "rsLukAfspiller": "Stop og luk afspilleren",
  "rsLydstyrke": "Lydstyrke",
  "rsAfspilIntern": "Afspil fil (Ctrl+P) i TidyTags egen afspiller",
  "rsFindBpmOgToneart": "Find BPM og toneart...",
  "rsFindBpmOgToneartHint": "Analysér lyden og skriv tempo og toneart i de afkrydsede filer",
  "rsOmskrivToneart": "Skriv toneart om til valgt notation...",
  "rsOmskrivToneartHint": "Skriv eksisterende toneart (fx 8A eller Am) i den notation, der er valgt under BPM og toneart",
  "rsAnalyserer": "Analyserer: %d af %d filer",
  "rsAnalyseIntetAtGoere": "Alle filerne har allerede de valgte værdier.",
  "rsTempoVarierer": "Tempoet skifter undervejs; tjek BPM:",
  "rsIngenToneart": "Ingen tydelig toneart:",
  "rsAnalyseFejl": "Kunne ikke analyseres:",
  "rsToneartOmskrevet": "%d af %d toneart-felter skrevet som %s",
  "rsUkendteToneart": "Ukendt toneart, ikke ændret:",
  "rsBeregnReplayGain": "Beregn ReplayGain...",
  "rsBeregnReplayGainHint": "Mål lydstyrken (EBU R128) og skriv ReplayGain-værdier i de afkrydsede filer",
  "rsFjernReplayGain": "Fjern ReplayGain...",
  "rsFjernReplayGainHint": "Slet ReplayGain-værdierne fra de afkrydsede filer",
  "rsReplayGainTitel": "ReplayGain",
  "rsRGIntetAtGoere": "Alle filerne har allerede ReplayGain.",
  "rsRGAfbrudt": "ReplayGain blev afbrudt - intet er gemt.",
  "rsRGStille": "stille - ingen gain",
  "rsRGAlbumIkkeSkrevet": "Album \"%s\": albumgain er ikke skrevet, fordi %d fil(er) ikke kunne måles.",
  "rsRGNogleFiler": "Nogle filer fik ikke ReplayGain",
  "rsRGIngenHarRG": "Ingen af filerne har ReplayGain.",
  "rsRGFjernSpm": "Fjern ReplayGain fra %d filer?",
  "rsIndstillingerMenu": "Indstillinger...",
  "rsIndstillingerMenuHint": "Alle indstillinger samlet ét sted",
  "rsIndstillingerTitel": "Indstillinger",
  "rsGenerelt": "Generelt",
  "rsCoverFane": "Cover",
  "rsFillisteFane": "Fillisten",
  "rsOmdoebningOgWeb": "Omdøbning og web",
  "rsSkalerStoreCoverAutomatisk": "Skalér store cover automatisk, når tags gemmes",
  "rsStoersteSideSetting": "Største side (pixel):",
  "rsJpegKvalitetSetting": "JPEG-kvalitet (1-100):",
  "rsKonverterPngTilJpegSetting": "Konvertér PNG til JPEG",
  "rsRtUdgivelsesdato": "%rt|Udgivelsesdato (hele datoen)",
  "rsDbitBitdybde": "%dbit|Bitdybde",
  "rsEncKodetAf": "%enc|Kodet af",
  "rsRndTilfaeldigtTal": "%rnd|Tilfældigt tal (4 cifre)",
  "rsMaskeEditorMenu": "Maske-editor...",
  "rsMaskeEditorTitel": "Maske-editor",
  "rsSletMappeCover": "Slet mappe-cover i de valgte mapper...",
  "rsSletMappeCoverHint": "Læg folder.jpg/cover.jpg/front.jpg (og .png) i papirkurven",
  "rsSkalerCoverIFilerne": "Skalér cover i filerne...",
  "rsSkalerCoverIFilerneHint": "Gør store billeder i filernes tag mindre (og evt. til JPEG)",
  "rsSkalerMappeCover": "Skalér mappe-cover...",
  "rsSkalerMappeCoverHint": "Gør store folder.jpg/cover.jpg-billeder mindre (og evt. til JPEG)",
  "rsBrugFilensCoverSomMappeCover": "Brug filens cover som mappe-cover",
  "rsSkalerStoreCoverVedGem": "Skalér store cover ved gem...",
  "rsSkalerStoreCoverVedGemHint": "Billeder større end den valgte størrelse gøres mindre, når tags gemmes",
  "rsSkalerCover": "Skalér cover",
  "rsSkalerCoverIDFiler": "Skalér billeder i %d filer til højst %d pixel?",
  "rsSkalerCoverIDMapper": "Skalér mappe-cover i %d mapper til højst %d pixel?",
  "rsLaegDMappeCoverIPapirkurven": "Læg %d cover-billeder fra %d mapper i papirkurven?",
  "rsDenMarkeredeFilHarIntetCover": "Den markerede fil har intet cover.",
  "rsKopierTilMappe": "Kopiér til mappe...",
  "rsKopierTilMappeHint": "Kopiér de afkrydsede/markerede filer til en anden mappe",
  "rsFlytTilMappe": "Flyt til mappe...",
  "rsFlytTilMappeHint": "Flyt de afkrydsede/markerede filer til en anden mappe",
  "rsSletFilerMenu": "Slet filer...",
  "rsSletFilerHint": "Læg de afkrydsede/markerede filer i papirkurven (Delete i fillisten)",
  "rsSletFiler": "Slet filer",
  "rsLaegDFilerIPapirkurven": "Læg %d filer i papirkurven?",
  "rsDFilerLagtIPapirkurven": "%d filer lagt i papirkurven",
  "rsKopierDFilerTilS": "Kopiér %d filer til %s?",
  "rsFlytDFilerTilS": "Flyt %d filer til %s?",
  "rsDFilerKopieretTilS": "%d filer kopieret til %s",
  "rsDFilerFlyttetTilS": "%d filer flyttet til %s",
  "rsHeleOrd": "Hele ord",
  "rsStoreSmaaBogstaver": "Store/små bogstaver",
  "rsTagtype": "Tagtype:",
  "rsAlleTagtyper": "Alle",
  "rsIngenTagsFilter": "Ingen tags",
  "rsTilpasKolonnebredder": "Tilpas kolonnebredder",
  "rsTilpasKolonnebredderHint": "Gør kolonnerne lige så brede som deres indhold",
  "rsTilpasKolonnerEfterMappeskift": "Tilpas kolonner efter mappeskift",
  "rsTilfaeldigRaekkefoelge": "Tilfældig rækkefølge",
  "rsTilfaeldigRaekkefoelgeHint": "Bland filerne i listen (fx før nummerering eller en playliste)",
  "rsKunstnerVaerktoejer": "Kunstner-værktøjer",
  "rsFjernTheForrest": "Fjern \"The\" forrest i Kunstner",
  "rsTheArtistTilArtistThe": "\"The Artist\" → \"Artist, The\"",
  "rsArtistTheTilTheArtist": "\"Artist, The\" → \"The Artist\"",
  "rsFornavnEfternavnTil": "\"Fornavn Efternavn\" → \"Efternavn, Fornavn\"",
  "rsEfternavnFornavnTil": "\"Efternavn, Fornavn\" → \"Fornavn Efternavn\"",
  "rsMpTagSynkroniseringMenu": "Mp3-tag-synkronisering...",
  "rsMpTagSynkroniseringHint": "Kopiér felterne mellem ID3v1 og ID3v2 i mp3-filer",
  "rsIngenMpFiler": "Ingen af de afkrydsede/markerede filer er mp3-filer.",
  "rsSynkroniserTagsIDMpFiler": "Synkronisér tags i %d mp3-filer?",
  "rsVaelgFelterDerIndsaettesID": "Vælg de felter, der indsættes i %d filer:",
  "rsAlbumkunstnerVedGem": "Albumkunstner ved gem",
  "rsAlbumkunstnerIngen": "Ingen automatik",
  "rsAlbumkunstnerHvisTom": "Kopiér Kunstner, hvis Albumkunstner er tom",
  "rsAlbumkunstnerAltid": "Kopiér altid Kunstner til Albumkunstner",
  "rsSpornumreMenu": "Spornumre...",
  "rsDiscogsTokenMenu": "Discogs-token...",
  "rsOpMenu": "Op",
  "rsTagVaerktoejer": "Tag-værktøjer",
  "rsCoverVaerktoejer": "Cover-værktøjer",
  "rsOmdoebningshandlingerMenu": "Omdøbningshandlinger",
  "rsKunstnerTitelMenu": "Byt Kunstner ↔ Titel",
  "rsKunstnerAlbumMenu": "Byt Kunstner ↔ Album",
  "rsAlbumTitelMenu": "Byt Album ↔ Titel",
  "rsBytToFelter": "Byt to felter...",
  "rsBytToVilkaarligeFelter": "Byt indholdet af to vilkårlige felter i de afkrydsede/markerede filer",
  "rsKopierFeltTilFelt": "Kopiér felt til felt...",
  "rsKopierTekstFraEtFelt": "Kopiér teksten fra ét felt til et andet, fx Kunstner til Albumkunstner",
  "rsRydMellemrumIFelter": "Ryd mellemrum i felter",
  "rsRydMellemrumHint": "Fjern mellemrum foran og bagved og dobbelte mellemrum i alle felter",
  "rsFjernTagsMenu": "Fjern tags...",
  "rsFjernTagsHint": "Fjern alle tags fra de afkrydsede/markerede filer",
  "rsLaegMappensCoverIndIFilerne": "Læg mappens cover ind i filerne",
  "rsLaegMappensCoverHint": "Gem folder.jpg/cover.jpg fra hver mappe som forside-cover i mappens filer",
  "rsGemFilernesCoverSomFolderJpg": "Gem filernes cover som folder.jpg",
  "rsGemFilernesCoverHint": "Gem coveret fra filernes tag som folder.jpg i mapper, der ikke har et",
  "rsAdministrerHandlinger": "Administrer handlinger...",
  "rsAdministrerHandlingerHint": "Opret og ret navngivne omdøbninger (filmaske og/eller mappemaske)",
  "rsOrdudskiftningerMenu": "Ordudskiftninger ved omdøbning...",
  "rsOrdudskiftningerHint": "Tekst der erstattes, og ord der altid staves ens, når filer og mapper omdøbes",
  "rsIngenFilerAendres": "Ingen af filerne ændres.",
  "rsAendreDFiler": "Ændre %d filer?",
  "rsBytSS": "Byt %s og %s",
  "rsBytFelter": "Byt felter",
  "rsFelt1": "Felt 1:",
  "rsFelt2": "Felt 2:",
  "rsKopierFelt": "Kopiér felt",
  "rsFraFelt": "Fra felt:",
  "rsTilFelt": "Til felt:",
  "rsKunHvisFeltetErTomt": "Kun hvis målfeltet er tomt",
  "rsKopierSTilS": "Kopiér %s til %s",
  "rsRydMellemrum": "Ryd mellemrum",
  "rsFjernTags": "Fjern tags",
  "rsFjernAlleTagsIDFiler": "Fjern alle tags fra %d filer?",
  "rsFjernTagsForklaring": "MP3, WAV/AIFF, APE, WavPack, Musepack og OptimFROG: tags fjernes helt. FLAC, Ogg, MP4 og WMA: alle felter og billeder ryddes; tekniske felter som ReplayGain bevares. Lyddata ændres ikke. Det kan ikke fortrydes.",
  "rsMappeCoverIFiler": "Mappens cover i filerne",
  "rsIngenAfMapperneHarEtCover": "Ingen af mapperne har et folder.jpg/cover.jpg (JPEG eller PNG).",
  "rsLaegMappensCoverIndIDFiler": "Læg mappens cover ind som forside-cover i %d filer?",
  "rsDFilerLiggerIMapperUdenCover": "%d filer ligger i mapper uden cover og springes over.",
  "rsCoverTilMappe": "Cover til mappe",
  "rsIngenMapperAtGemme": "Intet at gemme: %d mapper har allerede et cover, og i %d mapper har ingen af filerne et cover.",
  "rsGemFilernesCoverIDMapper": "Gem filernes cover som folder.jpg i %d mapper?\n(%d mapper har allerede et cover og %d mapper har ingen filer med cover - de springes over.)",
  "rsOmdoebningshandling": "Omdøbningshandling",
  "rsKoerHandlingenS": "Kør handlingen \"%s\"?",
  "rsFilerDOmdoebesMedS": "Filer: %d omdøbes med %s",
  "rsMapperneOmdoebesMedS": "Mapper: omdøbes bagefter med %s",
  "rsFilerMapper": "filer/mapper",
  "rsHandlingDFilerDMapperDFejl": "%s: %d filer og %d mapper omdøbt, %d fejl",
  "rsSprogLanguage": "Sprog (Language)",
  "rsSprog": "Sprog",
  "rsAutomatiskWindowsSprog": "Automatisk (Windows-sprog)",
  "rsSprogetSkiftesNaarTidytagGenstartes": "Sproget skiftes, når TidyTag startes igen. Genstart nu?",
  "rsMultiFilTagEditor": "Multi-fil-tag-editor",
  "rsFilerFlertal": "filer",
  "rsMapperFlertal": "mapper",
  "rsKunstner": "%1|Kunstner",
  "rsTitel": "%2|Titel",
  "rsAlbum": "%3|Album",
  "rsAar": "%4|År",
  "rsGenre": "%5|Genre",
  "rsSpor": "%6|Spor",
  "rsDisc": "%#|Disc",
  "rsFilnummer": "%8|Filnummer",
  "rsKommentar": "%9|Kommentar",
  "rsBBpm": "%b|BPM",
  "rsTSpilletid": "%t|Spilletid",
  "rsAaAlbumkunstner": "%aa|Albumkunstner",
  "rsCpKomponist": "%cp|Komponist",
  "rsCoDirigent": "%co|Dirigent",
  "rsLbPladeselskab": "%lb|Pladeselskab",
  "rsCatKatalognr": "%cat|Katalognr.",
  "rsGrpGruppering": "%grp|Gruppering",
  "rsRbRemixetAf": "%rb|Remixet af",
  "rsMdStemning": "%md|Stemning",
  "rsKeyToneart": "%key|Toneart",
  "rsExtFiltype": "%ext|Filtype",
  "rsKhzSamplerate": "%khz|Samplerate",
  "rsBindestreg": " - |\" - \" (bindestreg)",
  "rsEksempelSporKunstnerTitel": "%6 - %1 - %2|Eksempel: spor - kunstner - titel",
  "rsEksempelMapperPrKunstnerOg": "%1\\%3\\%6 - %2|Eksempel: mapper pr. kunstner og album",
  "rsDSpringOver": "%d|Spring over",
  "rsMappeniveau": "\\|\\ (mappeniveau)",
  "rsFilnavn2": "Filnavn",
  "rsTitel2": "Titel",
  "rsKunstner2": "Kunstner",
  "rsAar2": "År",
  "rsKommentar2": "Kommentar",
  "rsAlleFelter": "Alle felter",
  "rsBitrate2": "Bitrate",
  "rsTid": "Tid",
  "rsStoerrelse": "Størrelse",
  "rsRenameNoter": "Flere variabler under \"Variabler\". \\ laver mapper, fx  %1\\%3\\%6 - %2\nGælder de afkrydsede filer (ellers de markerede).",
  "rsKunFelterMedFluebenBliver": "1. Kun felter med flueben bliver ændret (et felt får flueben, når du skriver i det).\n2. Tags gemmes i de afkrydsede filer (ellers de markerede).\n3. Et tomt felt med flueben bliver ryddet.\n4. \"Alle felter...\" redigerer flere felter og cover på én gang.",
  "rsF2TFiltypeHint": "Filtypen (fx .mp3) fjernes automatisk, før filnavnet sammenlignes med masken.",
  "rsF2TNoter": "\\ bruger mappenavne, fx  %1\\%3\\%6 - %2\nGælder de afkrydsede filer (ellers de markerede).",
  "rsAabnMappe": "Åbn mappe...",
  "rsAabnEnMappe": "Åbn en mappe",
  "rsOpdaterFillisten": "Opdater fillisten",
  "rsLaesMappenIgenF": "Læs mappen igen (F5)",
  "rsRedigerTag": "Rediger tag...",
  "rsRedigerTagForDenMarkerede": "Rediger tag for den markerede fil (Enter)",
  "rsRetFelterOgCoverI": "Ret felter og cover i alle afkrydsede (eller markerede) filer",
  "rsOmdoebMapperneUdFraFilernes": "Omdøb mapperne ud fra filernes tags",
  "rsAfspilFil": "Afspil fil",
  "rsAfspilDenMarkeredeFil": "Afspil den markerede fil",
  "rsVisIStifinder": "Vis i Stifinder",
  "rsAfslut": "Afslut",
  "rsMarkerAlle": "Markér alle",
  "rsFjernMarkering": "Fjern markering",
  "rsAfkrydsMarkeredeFilerMellemrum": "Afkryds markerede filer\tMellemrum",
  "rsAfkrydsDeMarkeredeFiler": "Afkryds de markerede filer",
  "rsFjernAfkrydsningFraMarkeredeFiler": "Fjern afkrydsning fra markerede filer",
  "rsAfkrydsAlleFiler": "Afkryds alle filer",
  "rsAfkrydsAlleFilerIListen": "Afkryds alle filer i listen",
  "rsFjernAlleAfkrydsninger": "Fjern alle afkrydsninger",
  "rsInverterAfkrydsning": "Inverter afkrydsning",
  "rsKopierTag": "Kopiér tag",
  "rsKopierTagFraDenMarkerede": "Kopiér tag fra den markerede fil",
  "rsIndsaetTag": "Indsæt tag",
  "rsIndsaetDetKopieredeTagUndtagen": "Indsæt det kopierede tag (undtagen titel og spor) i de afkrydsede/markerede filer",
  "rsFlytFilOp": "Flyt fil op",
  "rsFlytDeMarkeredeFilerEt": "Flyt de markerede filer et trin op (manuel rækkefølge)",
  "rsFlytFilNed": "Flyt fil ned",
  "rsFlytDeMarkeredeFilerEt2": "Flyt de markerede filer et trin ned (manuel rækkefølge)",
  "rsEksporterImporterTags": "Eksportér/importér tags...",
  "rsEksporterTilCsvTxtHtml": "Eksportér til CSV/TXT/HTML/XML eller importér fra CSV/XLSX",
  "rsFindFiltrer": "Find / filtrér...",
  "rsFiltrerFillisten": "Filtrér fillisten",
  "rsVaerktoejspanel": "Værktøjspanel",
  "rsVisSkjulVaerktoejspaneletF": "Vis/skjul værktøjspanelet (F8)",
  "rsMappepanel": "Mappepanel",
  "rsAdresselinje": "Adresselinje",
  "rsFilterlinje": "Filterlinje",
  "rsSoegIUndermapper": "Søg i undermapper",
  "rsMedtagFilerIUndermapper": "Medtag filer i undermapper",
  "rsGemAfkrydsedeMarkeredeFilerSom": "Gem afkrydsede/markerede filer som playliste...",
  "rsGemAlleFilerSomPlayliste": "Gem alle filer som playliste...",
  "rsVisFanebladetOmdoebFiler": "Vis fanebladet Omdøb filer",
  "rsVisFanebladetMultiFilTag": "Vis fanebladet Multi-fil-tag-editor",
  "rsTagsFraFilnavn": "Tags fra filnavn",
  "rsVisFanebladetTagsFraFilnavn": "Vis fanebladet Tags fra filnavn",
  "rsOmdoebFilerMedForhaandsvisning": "Omdøb filer med forhåndsvisning...",
  "rsTagsFraFilnavnMedForhaandsvisning": "Tags fra filnavn med forhåndsvisning...",
  "rsFormaterEllerNummererSpornumre": "Formatér eller nummerér spornumre",
  "rsWebOpslagMusicbrainzDiscogs": "Web-opslag (MusicBrainz/Discogs)...",
  "rsHentTitlerSpornumreOgCover": "Hent titler, spornumre og cover fra MusicBrainz eller Discogs",
  "rsFortrydOmdoebning": "Fortryd omdøbning",
  "rsGivDeSenestOmdoebteFiler": "Giv de senest omdøbte filer/mapper deres gamle navne igen",
  "rsBevarFilernesDatoVedGem": "Bevar filernes dato ved gem",
  "rsTastaturgenveje": "Tastaturgenveje",
  "rsOmTidytag": "Om TidyTag...",
  "rsGaaEnMappeOp": "Gå en mappe op",
  "rsFavoritter": "Favoritter",
  "rsFavoritmapper": "Favoritmapper",
  "rsNyMappe2": "Ny mappe...",
  "rsOpretEnUndermappeIDen": "Opret en undermappe i den åbne mappe",
  "rsOpdaterMappetraeet": "Opdater mappetræet",
  "rsSkjulMappepanelet": "Skjul mappepanelet",
  "rsFiler": "&Filer",
  "rsRediger": "&Rediger",
  "rsVis": "&Vis",
  "rsPlayliste": "&Playliste",
  "rsVaerKtoejer": "Vær&ktøjer",
  "rsIndstillinger": "&Indstillinger",
  "rsHjaelp": "&Hjælp",
  "rsIkkeUnderstoettetEndnu": "(ikke understøttet endnu)",
  "rsManuelRaekkefoelgeKlikPaaEn": "Manuel rækkefølge - klik på en kolonneoverskrift for at sortere igen",
  "rsVentVenligstTilAlleTags": "Vent venligst, til alle tags er læst.",
  "rsAfkrydsedeFilerD": "Afkrydsede filer (%d)",
  "rsMarkeredeFilerD": "Markerede filer (%d)",
  "rsAfkrydsEllerMarkerDeFiler": "Afkryds (☑) eller markér de filer, det skal gælde.",
  "rsMappenFindesIkke": "Mappen findes ikke:",
  "rsLaeserTagsDAfD": "Læser tags: %d af %d filer...",
  "rsSoegerEfterFiler": "Søger efter filer...",
  "rsLaeserTags": "Læser tags",
  "rsSoegerEfter": "Søger efter",
  "rsFilerDDSkjult": "Filer: %d (+%d skjult)",
  "rsFilerIAltD": "Filer i alt: %d",
  "rsMarkeredeD": "Markerede: %d",
  "rsSamletTid": "Samlet tid: ",
  "rsMarkeretTid": "Markeret tid: ",
  "rsAfkrydsetD": "Afkrydset: %d",
  "rsFortrydOmdoebningAfDS": "Fortryd omdøbning af %d %s",
  "rsGivDFilerMapperDeres": "Giv %d filer/mapper deres tidligere navn igen?",
  "rsDFilerMapperFikDeres": "%d filer/mapper fik deres gamle navn igen",
  "rsDFilerMapperFikDeres2": "%d filer/mapper fik deres gamle navn igen. Problemer:",
  "rsMangler": "Mangler: ",
  "rsUgyldigMaske": "(ugyldig maske)",
  "rsFilnavnetPasserIkkeTilMasken": "(filnavnet passer ikke til masken)",
  "rsEksempel": "Eksempel",
  "rsAlleFilerHarAlleredeDet": "Alle filer har allerede det navn, masken giver.",
  "rsIntetAtOmdoebe": "Intet at omdøbe",
  "rsOmdoebDFilerS": "Omdøb %d filer?%s",
  "rsDSpringesOverBrugForhaandsvis": " (%d springes over - brug \"Forhåndsvis...\" for at se hvorfor)",
  "rsDFilerOmdoebtDFejl": "%d filer omdøbt, %d fejl",
  "rsNogleFilerBlevIkkeOmdoebt": "Nogle filer blev ikke omdøbt",
  "rsSDAfD": "%s: %d af %d...",
  "rsSGemtIDFiler": "%s: gemt i %d filer, %d fejl%s",
  "rsDSprungetOverFiltype": ", %d sprunget over (filtype)",
  "rsGemTags": "Gem tags",
  "rsDisseFelterBliverRyddet": "Disse felter bliver ryddet: ",
  "rsIntetAtSkrive": "Intet at skrive",
  "rsIngenFilerAendresDPasser": "Ingen filer ændres (%d passer ikke til masken). Brug \"Forhåndsvis...\" for at se detaljer.",
  "rsSkrivTagsFraFilnavnetI": "Skriv tags fra filnavnet i %d filer?%s",
  "rsDPasserIkkeTilMasken": " (%d passer ikke til masken og springes over)",
  "rsIntetBilledeTraekEtBillede": "Intet billede. Træk et billede hertil.",
  "rsSDxD": "%s  %dx%d",
  "rsIntetCoverTraekEtBillede": "Intet cover. Træk et billede hertil.",
  "rsSDxDDBillede": "%s  %dx%d  (%d billede)",
  "rsSDxDDBilleder": "%s  %dx%d  (%d billeder)",
  "rsMappensCover": "Mappens cover",
  "rsSFindesAlleredeErstatDet": "%s findes allerede. Erstat det?",
  "rsBilledetKunneIkkeGemmes": "Billedet kunne ikke gemmes:",
  "rsMappensCoverGemtSom": "Mappens cover gemt som ",
  "rsFilensCover": "Filens cover",
  "rsSaetBilledetSomForsideCover": "Sæt billedet som forside-cover i %d filer?",
  "rsVaelgMappe": "Vælg mappe",
  "rsAfkrydsEllerMarkerFilerneFra": "Afkryds (☑) eller markér filerne fra ét album, og prøv igen.",
  "rsTagKopieretFra": "Tag kopieret fra ",
  "rsIndsaetDetKopieredeTagI": "Indsæt det kopierede tag i %d filer?\nAlle felter undtagen titel og spornummer overskrives.",
  "rsDerErIngenFilerAt": "Der er ingen filer at gemme.",
  "rsGemPlayliste": "Gem playliste",
  "rsPlaylisteUtfMUM": "Playliste (UTF-8) (*.m3u8)|*.m3u8|Playliste (*.m3u)|*.m3u",
  "rsPlaylisteMedDFilerGemt": "Playliste med %d filer gemt: %s",
  "rsDiscogsTokenGemt": "Discogs-token gemt",
  "rsEnterDobbeltklikRedigerTagFor": "Enter / dobbeltklik\tRediger tag for den markerede fil\nMellemrum\t\tAfkryds/fjern afkrydsning på markerede filer\nF4\t\t\tOmdøb filer\nCtrl+F4\t\tMulti-fil-tag-editor\nShift+F4\t\tTags fra filnavn\nF8\t\t\tVis/skjul værktøjspanelet\nF5\t\t\tOpdater fillisten\nCtrl+E\t\tRediger flere filer\nCtrl+T\t\tSpornumre\nCtrl+W\t\tWeb-opslag\nCtrl+Z\t\tFortryd omdøbning\nCtrl+Shift+C / V\tKopiér / indsæt tag\nCtrl+Op / Ned\tFlyt markerede filer op / ned\nCtrl+Shift+X\tEksportér / importér tags\nCtrl+F\t\tFiltrér listen (Esc rydder filteret)\nCtrl+O\t\tÅbn mappe\nAlt+Backspace\tMappe op",
  "rsOmTidytag2": "Om TidyTag",
  "rsVersion": "Version %s - fri software under GPL-3.0",
  "rsTidytagTagEditorOgMusikorganisator": "TidyTag - tag-editor og musikorganisator\nLavet med Tauri, Rust og JavaScript.",
  "rsWebDataMusicbrainzMusicbrainzOrg": "Web-data: MusicBrainz (musicbrainz.org), Cover Art Archive og Discogs.",
  "rsIndstillinger2": "Indstillinger: ",
  "rsTilfoejDenAabneMappe": "Tilføj den åbne mappe",
  "rsFjernDenAabneMappe": "Fjern den åbne mappe",
  "rsNyMappe3": "Ny mappe",
  "rsNavnPaaDenNyeMappe": "Navn på den nye mappe i ",
  "rsMappenKunneIkkeOprettes": "Mappen kunne ikke oprettes:",
  "rsMappeOprettet": "Mappe oprettet: "
 },
 "unitRs": {
  "exportimportform": {
   "rsAlleFilerIListenD": "Alle filer i listen (%d)",
   "rsVaelgMindstEnKolonne": "Vælg mindst én kolonne.",
   "rsEksportenMislykkedes": "Eksporten mislykkedes:",
   "rsDFilerEksporteretTilS": "%d filer eksporteret til\n%s",
   "rsFilenKunneIkkeLaeses": "Filen kunne ikke læses: ",
   "rsTom": "(tom)",
   "rsDFilerGemtDFejl": "%d filer gemt   ·   %d fejl",
   "rsDAendresDUaendretD": "%d ændres   ·   %d uændret   ·   %d uden fil   ·   %d tvetydige   ·   %d kan ikke gemmes",
   "rsImporterTags": "Importér tags",
   "rsSkrivDeImporteredeVaerdierI": "Skriv de importerede værdier i %d filer?",
   "rsSkriverS": "Skriver %s..."
  },
  "exportimport": {
   "rsCsvTilExcelSemikolon": "CSV til Excel (semikolon)",
   "rsCsvKomma": "CSV (komma)",
   "rsTekstTabulator": "Tekst (tabulator)",
   "rsAendres": "Ændres",
   "rsUaendret": "Uændret",
   "rsIngenFilPasser": "Ingen fil passer",
   "rsFlereFilerPasser": "Flere filer passer",
   "rsFiltypenKanIkkeGemmes": "Filtypen kan ikke gemmes",
   "rsGemt": "Gemt",
   "rsFejl": "Fejl",
   "rsFilnavn": "Filnavn",
   "rsSti": "Sti",
   "rsMappe": "Mappe",
   "rsVarighed": "Varighed",
   "rsBitrate": "Bitrate",
   "rsSamplerate": "Samplerate",
   "rsCodec": "Codec",
   "rsStoerrelseByte": "Størrelse (byte)",
   "rsCover": "Cover",
   "rsJa": "Ja",
   "rsNej": "Nej",
   "rsRegnearketHarIntetFoersteArk": "Regnearket har intet første ark (xl/worksheets/sheet1.xml)",
   "rsDetGamleXlsFormatUnderstoettes": "Det gamle .xls-format understøttes ikke. Gem regnearket som .xlsx eller .csv.",
   "rsFilenHarIngenDataraekker": "Filen har ingen datarækker.",
   "rsDerManglerEnKolonneSti": "Der mangler en kolonne \"Sti\" eller \"Filnavn\" til at finde filerne.",
   "rsIngenKolonneoverskrifterSvarerTilTag": "Ingen kolonneoverskrifter svarer til tag-felter (fx \"Titel\", \"Kunstner\", \"Album\").",
   "rsFelter": "Felter: ",
   "rsFilerFindesViaSti": ".  Filer findes via \"Sti\".",
   "rsFilerFindesViaFilnavn": ".  Filer findes via \"Filnavn\"."
  },
  "weblookupform": {
   "rsWebOpslagDFiler": "Web-opslag - %d filer",
   "rsSkrivKunstnerOgAlbumOg": "Skriv kunstner og album - eller kunstner og sang for at finde albummet - og tryk Søg.",
   "rsDiscogsKraeverEtPersonligtToken": "Discogs kræver et personligt token til søgning - tryk \"Discogs-token...\".",
   "rsTrykSoeg": "Tryk Søg.",
   "rsLavEtPersonligtTokenPaa": "Lav et personligt token på discogs.com: Settings > Developers > Generate new token.\nIndsæt det her (det gemmes kun på denne computer, i TidyTags indstillingsfil):",
   "rsDiscogsTokenFjernet": "Discogs-token fjernet.",
   "rsDiscogsTokenGemtTrykSoeg": "Discogs-token gemt. Tryk Søg.",
   "rsFejl": "Fejl: ",
   "rsSoegerPaa": "Søger på ",
   "rsIngenUdgivelserFundetProevMed": "Ingen udgivelser fundet. Prøv med færre ord eller en anden stavemåde.",
   "rsDUdgivelserFundetPaaS": "%d udgivelser fundet på %s. Vælg den rigtige (dato, format og katalognummer hjælper).",
   "rsHenterSporliste": "Henter sporliste...",
   "rsFilerneErParretEfterDeres": "Filerne er parret efter deres spornumre. Henter cover...",
   "rsFilerneErParretEfterTitler": "Filerne er parret efter deres titler. Henter cover...",
   "rsFilenErParretMedSangen": "Filen er parret med sangen fra søgningen. Henter cover...",
   "rsFilerneErParretIListens": "Filerne er parret i listens rækkefølge - ret med Op/Ned. Henter cover...",
   "rsHenterCover": " Henter cover...",
   "rsIntetCoverFundet": "Intet cover fundet",
   "rsCoverDxDDKb": "Cover: %dx%d, %d KB",
   "rsIntetSporFilenAendresIkke": "(intet spor - filen ændres ikke)",
   "rsVaelgHvadDerSkalSkrives": "Vælg, hvad der skal skrives.",
   "rsSkrivTags": "Skriv tags",
   "rsSkrivOplysningerFraSI": "Skriv oplysninger fra \"%s\" i %d filer?",
   "rsSkriver": "Skriver ",
   "rsFindesAlleredeIkkeOverskrevet": " findes allerede - ikke overskrevet",
   "rsGemtIDFilerD": "Gemt i %d filer   ·   %d fejl   ·   %d sprunget over (filtype)",
   "rsCoverGemtIDMapper": "   ·   cover gemt i %d mapper",
   "rsBemaerk": "Bemærk",
   "rsWebOpslagBatch": "Web-opslag %d af %d - %d filer",
   "rsSpringOver": "Spring over",
   "rsStop": "Stop"
  },
  "musicbrainz": {
   "rsKunneIkkeStarteNetvaerksforbindelsenFejl": "Kunne ikke starte netværksforbindelsen (fejl %d)",
   "rsIngenForbindelseTilSFejl": "Ingen forbindelse til %s (fejl %d). Tjek internetforbindelsen.",
   "rsForbindelsenBlevAfbrudtFejlD": "Forbindelsen blev afbrudt (fejl %d)",
   "rsWebOpslagUnderstoettesKunPaa": "Web-opslag understøttes kun på Windows i denne version",
   "rsMusicbrainzHarTravltLigeNu": "MusicBrainz har travlt lige nu (503). Prøv igen om et øjeblik.",
   "rsMusicbrainzKenderIkkeDenneUdgivelse": "MusicBrainz kender ikke denne udgivelse",
   "rsMusicbrainzSvaredeMedFejlD": "MusicBrainz svarede med fejl %d",
   "rsBlandet": "Blandet",
   "rsUventetSvarFraMusicbrainz": "Uventet svar fra MusicBrainz",
   "rsSkrivKunstnerOgEllerAlbum": "Skriv kunstner og/eller album",
   "rsSkrivSangensTitel": "Skriv sangens titel"
  },
  "discogs": {
   "rsDiscogsForMangeForespoergslerVent": "Discogs: for mange forespørgsler - vent et minut og prøv igen.",
   "rsDiscogsAfvisteDitTokenTjek": "Discogs afviste dit token. Tjek det under \"Discogs-token...\".",
   "rsDiscogsKenderIkkeDenneUdgivelse": "Discogs kender ikke denne udgivelse",
   "rsDiscogsSvaredeMedFejlD": "Discogs svarede med fejl %d",
   "rsUventetSvarFraDiscogs": "Uventet svar fra Discogs",
   "rsSoegningPaaDiscogsKraeverEt": "Søgning på Discogs kræver et personligt token. Tryk \"Discogs-token...\" og indsæt det token, du kan lave på discogs.com under Settings > Developers."
  },
  "tooldialogs": {
   "rsWebOpslagTitel": "Web-opslag",
   "rsAlbumEllerLoeseSange": "Er filerne et album eller løse sange?",
   "rsOpslagPrAlbum": "Album - ét opslag pr. album (filer i samme mappe med samme albumnavn)",
   "rsOpslagPrFil": "Løse sange - ét opslag pr. fil (albummet findes ud fra kunstner og titel)",
   "rsOpslagHjaelp": "Opslagene vises ét ad gangen og søger selv. Når du trykker \"Skriv tags\", går den videre til det næste; \"Spring over\" springer det over, og \"Stop\" afslutter.",
   "rsGenrelisteTitel": "Genreliste",
   "rsStandardgenrer": "Standardgenrer (fjern fluebenet for at skjule en genre):",
   "rsEgneGenrer": "Egne genrer (én pr. linje):",
   "rsReplayGain": "ReplayGain",
   "rsBpmOgToneart": "BPM og toneart",
   "rsParTelefon": "Tilføj telefon",
   "rsFundneTelefoner": "Telefoner med Pocket Server på dit Wi-Fi:",
   "rsParringskode": "Parringskode (vises i appen på telefonen):",
   "rsFindBpm": "Find BPM (tempo)",
   "rsTempointerval": "Tempointerval:",
   "rsDecimaler": "Decimaler:",
   "rsHeleTal": "Hele tal (128)",
   "rsEnDecimal": "1 decimal (128.0)",
   "rsToDecimaler": "2 decimaler (128.00)",
   "rsFindToneart": "Find toneart",
   "rsNotation": "Skrives som:",
   "rsNotationMusikalsk": "Musikalsk (Am, F#)",
   "rsNotationCamelot": "Camelot (8A, 2B)",
   "rsNotationOpenKey": "Open Key (1m, 7d)",
   "rsAnalyseSpringOver": "Spring felter over, der allerede har en værdi",
   "rsAnalyseHjaelp": "Tempoet søges inden for intervallet, som er én oktav, så halvt eller dobbelt tempo undgås: 85-170 passer til det meste, 100-200 til drum && bass, 70-140 til hiphop og ballader. Numre, hvor tempoet skifter undervejs, nævnes bagefter. Toneart findes ud fra hele nummeret.",
   "rsRGSporOgAlbum": "Beregn sporgain og albumgain",
   "rsRGKunSpor": "Beregn kun sporgain",
   "rsRGSpringOver": "Spring filer over, der allerede har ReplayGain (for album: hele albummet)",
   "rsRGHjaelp": "ReplayGain 2.0 (EBU R128, -18 LUFS). Albumgain beregnes for filerne i samme mappe med samme albumnavn, så de beholder deres indbyrdes styrke. Lyden ændres ikke; afspilleren bruger værdierne. MP3, M4A, WMA og FLAC afkodes af Windows; Ogg, Opus, APE, WavPack, Musepack og OptimFROG kræver, at Windows har en codec til dem.",
   "rsRGMaaler": "Måler lydstyrke: %d af %d filer",
   "rsRGAfbryd": "Afbryd",
   "rsFra": "Fra:",
   "rsTil": "Til:",
   "rsOrdudskiftninger": "Ordudskiftninger ved omdøbning",
   "rsErstatTekst": "Erstat tekst (skelner mellem store og små bogstaver; mellemrum tæller med):",
   "rsErstat": "Erstat",
   "rsMed": "Med",
   "rsFasteOrd": "Ord der altid skrives sådan (hele ord, et pr. linje, fx AC/DC eller ABBA):",
   "rsOrdHjaelp": "Bruges af alle omdøbninger efter versalskift. Faste ord først, så udskiftninger.",
   "rsOmdoebningshandlinger": "Omdøbningshandlinger",
   "rsHandlinger": "Handlinger:",
   "rsNavn": "Navn:",
   "rsFilnavnsmaske": "Filnavnsmaske:",
   "rsMappemaske": "Mappemaske (omdøber mapperne bagefter):",
   "rsTilfoej": "Tilføj",
   "rsFjern": "Fjern",
   "rsNyHandling": "Ny handling",
   "rsHandlingHjaelp": "En handling omdøber de afkrydsede (eller markerede) filer med filnavnsmasken og derefter deres mapper med mappemasken. Versaler og ordudskiftninger følger indstillingerne i fanebladet Omdøb filer. Handlingerne findes i menuen Værktøjer.",
   "rsGivHandlingenEtNavn": "Giv handlingen et navn og mindst én maske.",
   "rsMpTagSynkronisering": "Mp3-tag-synkronisering",
   "rsRetning": "Retning",
   "rsIdV1TilIdV2": "Kopiér fra ID3v1 til ID3v2",
   "rsIdV2TilIdV1": "Kopiér fra ID3v2 til ID3v1 (opretter ID3v1 om nødvendigt)",
   "rsHvisTagFindes": "Hvis måltagget allerede findes",
   "rsSkrivIkke": "Skriv ikke tagget",
   "rsKunTommeFelter": "Udfyld kun tomme felter",
   "rsOverskrivFelter": "Overskriv felterne",
   "rsSyncHjaelp": "Felter: titel, kunstner, album, år, kommentar, spor og genre. ID3v1 kan kun rumme 30 tegn pr. felt og kun vesteuropæiske bogstaver.",
   "rsAlle": "Alle",
   "rsMaskeEditor": "Maske-editor",
   "rsMaske": "Maske:",
   "rsEksempelColon": "Eksempel:",
   "rsVariabler": "Variabler (klik for at indsætte)",
   "rsGemteMasker": "Gemte masker (dobbeltklik for at bruge)",
   "rsGemMasken": "Gem masken",
   "rsStoersteSide": "Største side (pixel):",
   "rsJpegKvalitet": "JPEG-kvalitet (1-100):",
   "rsKonverterPngTilJpeg": "Konvertér PNG til JPEG",
   "rsSkaleringHjaelp": "Billeder, der allerede er mindre, ændres ikke (undtagen ved konvertering til JPEG).",
   "rsIngen": "Ingen"
  },
  "tracktoolsform": {
   "rsFormaterEksisterendeSpornumre": "Formatér eksisterende spornumre",
   "rsNummererIListensRaekkefoelge": "Nummerér i listens rækkefølge",
   "rsAendres": "Ændres",
   "rsUaendret": "Uændret",
   "rsFiltypenKanIkkeGemmesEndnu": "Filtypen kan ikke gemmes endnu",
   "rsGemt": "Gemt",
   "rsFejl": "Fejl",
   "rsAlleFilerIListenD": "Alle filer i listen (%d)",
   "rsDFilerGemtDFejl": "%d filer gemt   ·   %d fejl",
   "rsDAendresDUaendretD": "%d ændres   ·   %d uændret   ·   %d kan ikke gemmes",
   "rsGemSpornumre": "Gem spornumre",
   "rsGemNyeSpornumreID": "Gem nye spornumre i %d filer?",
   "rsGemmerDAfDS": "Gemmer %d af %d: %s"
  },
  "tageditform": {
   "rsIngenTags": "ingen",
   "rsSorteringsfelterBestemmerHvordanAfspillereSorterer": "Sorteringsfelter bestemmer, hvordan afspillere sorterer, fx \"Beatles, The\" eller \"Nielsen, Carl\", uden at ændre det viste navn.",
   "rsRGEditorHjaelp": "Beregnes med Værktøjer > ReplayGain. Gain skrives som \"-6.52 dB\", peak som \"0.988553\".",
   "rsRedigerTagDAfD": "Rediger tag (%d af %d) - %s",
   "rsFejlVedLaesning": "Fejl ved læsning: ",
   "rsSSDKbitS": "%s  ·  %s  ·  %d kbit/s  ·  %d Hz  ·  %d kanaler  ·  Tags: %s",
   "rsKanIkkeGemmeDenneFiltype": "   (kan ikke gemme denne filtype endnu)",
   "rsIntetBillede": "Intet billede",
   "rsBilledeDAfDS": "Billede %d af %d  ·  %s  ·  %s",
   "rsDxD": "  ·  %dx%d",
   "rsDKb": "  ·  %d KB",
   "rsGem": "Gem *",
   "rsGem2": "Gem",
   "rsKunneIkkeGemme": "Kunne ikke gemme",
   "rsTagsBlevIkkeGemtI": "Tags blev ikke gemt i",
   "rsGemAendringer": "Gem ændringer?",
   "rsDerErAendringerSomIkke": "Der er ændringer, som ikke er gemt. Vil du gemme dem?",
   "rsKunJpegOgPngBilleder": "Kun JPEG- og PNG-billeder kan bruges som cover.",
   "rsPngBilledePng": "PNG-billede|*.png",
   "rsJpegBilledeJpg": "JPEG-billede|*.jpg"
  },
  "multieditform": {
   "rsForskelligeVaerdier": "(forskellige værdier)",
   "rsRedigerFlereFiler": "Rediger flere filer - ",
   "rsAendringerneGemmesIDFiler": "Ændringerne gemmes i %d filer. Kun felter med flueben ændres; et tomt felt med flueben bliver ryddet.",
   "rsGemIDFiler": "Gem i %d filer",
   "rsSaetFluebenForAtGemme": "Sæt flueben for at gemme dette felt",
   "rsKunJpegOgPngBilleder": "Kun JPEG- og PNG-billeder kan bruges som cover.",
   "rsDKb": "  (%d KB)",
   "rsSaetFluebenVedDeFelter": "Sæt flueben ved de felter, der skal gemmes.",
   "rsRydFelter": "Ryd felter",
   "rsFelterneSErTommeOg": "Felterne %s er tomme og bliver ryddet i %d filer. Fortsæt?",
   "rsGem": "Gem",
   "rsGemAendringerneIDFiler": "Gem ændringerne i %d filer?",
   "rsAnnuller": "Annuller",
   "rsGemmerDAfDS": "Gemmer %d af %d: %s",
   "rsGemtIDFilerD": "Gemt i %d filer   ·   %d sprunget over (filtypen kan ikke gemmes endnu)   ·   %d fejl",
   "rsAfbrudt": "Afbrudt.  ",
   "rsNogleFilerBlevIkkeGemt": "Nogle filer blev ikke gemt",
   "rsLuk": "Luk"
  },
  "renamecore": {
   "rsUaendret": "Uændret",
   "rsHvertOrdMedStort": "Hvert Ord Med Stort",
   "rsFoersteBogstavStort": "Første bogstav stort",
   "rsSmaaBogstaver": "små bogstaver",
   "rsStoreBogstaver": "STORE BOGSTAVER",
   "rsOmdoebes": "Omdøbes",
   "rsManglerFelt": "Mangler felt",
   "rsFindesAllerede": "Findes allerede",
   "rsSammeNavnSomEnAnden": "Samme navn som en anden fil",
   "rsUgyldigtNavn": "Ugyldigt navn",
   "rsOmdoebt": "Omdøbt",
   "rsFejl": "Fejl",
   "FolderVariablesHelp": "%1 Kunstner   %3 Album   %4 År   %5 Genre   %# Disc   %aa Albumkunstner   %cp Komponist\n%f Nuværende mappenavn.  Kun værdier, der er ens for alle filer i mappen, kan bruges\n(er kunstnerne forskellige, bruges albumkunstneren).\nBrug \\ for undermapper, fx  %1\\%4 - %3",
   "RenameVariablesHelp": "%1 Kunstner   %2 Titel   %3 Album   %4 År   %5 Genre   %6 Spor   %# Disc\n%7 Filnavn   %8 Filnummer   %9 Kommentar   %0 Bitrate   %b BPM   %t Spilletid\n%aa Albumkunstner   %cp Komponist   %co Dirigent   %lb Pladeselskab   %cat Katalognr.\n%grp Gruppering   %rb Remixet af   %md Stemning   %key Toneart   %ext Filtype   %khz Samplerate\nBrug \\ for at lave mapper, fx  %1\\%3\\%6 - %2",
   "rsForskellige": " (forskellige)",
   "rsIndeholderEnAndenValgtMappe": "indeholder en anden valgt mappe",
   "rsKanIkkeFlyttesIndI": "kan ikke flyttes ind i sig selv",
   "rsStienErForLang": "stien er for lang",
   "rsKunneIkkeOpretteMappen": "kunne ikke oprette mappen ",
   "rsFindesIkkeLaengere": ": findes ikke længere",
   "rsDerLiggerAlleredeEnFil": ": der ligger allerede en fil med det navn"
  },
  "filenametags": {
   "FileToTagVariablesHelp": "%1 Kunstner   %2 Titel   %3 Album   %4 År   %5 Genre   %6 Spor   %# Disc\n%9 Kommentar   %b BPM   %aa Albumkunstner   %cp Komponist   %co Dirigent   %lb Pladeselskab\n%d Spring over\nFiltypen fjernes automatisk. Brug \\ for mappenavne, fx  %1\\%3\\%6 - %2"
  },
  "renameform": {
   "rsOmdoebMapperUdFraTags": "Omdøb mapper ud fra tags",
   "rsNuvaerendeMappe": "Nuværende mappe",
   "rsNyMappe": "Ny mappe",
   "rsOmdoebMapper": "Omdøb mapper",
   "rsSDMapper": "%s - %d mapper",
   "rsAlleFilerIListenD": "Alle filer i listen - %d mapper",
   "rsAlleFilerIListenD2": "Alle filer i listen (%d)",
   "rsDOmdoebesDUaendretD": "%d omdøbes   ·   %d uændret   ·   %d springes over",
   "rsDOmdoebtDFejlKan": "%d omdøbt   ·   %d fejl   ·   kan fortrydes fra hovedvinduet",
   "rsOmdoebDMapper": "Omdøb %d mapper?",
   "rsOmdoebFiler": "Omdøb filer",
   "rsOmdoebDFiler": "Omdøb %d filer?"
  },
  "filetotagform": {
   "rsKlar": "Klar",
   "rsUaendret": "Uændret",
   "rsPasserIkkeTilMasken": "Passer ikke til masken",
   "rsFiltypenKanIkkeGemmesEndnu": "Filtypen kan ikke gemmes endnu",
   "rsGemt": "Gemt",
   "rsFejl": "Fejl",
   "rsAlleFilerIListenD": "Alle filer i listen (%d)",
   "rsFil": "Fil",
   "rsStatus": "Status",
   "rsDFilerGemtDFejl": "%d filer gemt   ·   %d fejl",
   "rsDKlarDUaendretD": "%d klar   ·   %d uændret   ·   %d passer ikke   ·   %d kan ikke gemmes",
   "rsSkrivTags": "Skriv tags",
   "rsSkrivTagsIDFiler": "Skriv tags i %d filer?",
   "rsSkriverDAfDS": "Skriver %d af %d: %s"
  }
 }
};
});
