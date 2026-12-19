🌐 [English](Menus) · **Polski** · [简体中文](Menus-ZH) · [한국어](Menus-KO)

# Menu

Pasek menu ma siedem menu: **Plik · Edycja · Wstawianie · Rozmieść · Widok · Ustawienia · Pomoc**. Układ jest taki jak w pozostałych programach, bez ich menu **Maszyna** i menu ich procesu.

* W **Windows i Linuksie** pasek menu jest w oknie. Widać go w edytorze, nie na ekranie startowym.
* W **macOS** menu są na systemowym pasku, z menu aplikacji **BaseCreator** (**About BaseCreator**, **Zakończ**) i **Window**.
* Pozycja, której teraz nie da się użyć, jest szara. Przełącznik ma ptaszek, gdy jest włączony.

## Plik

| Pozycja | Klawisz | Co robi |
|---|---|---|
| **Nowy** | Ctrl+N | Nowy, pusty rysunek w osobnej karcie. |
| **Otwórz…** | Ctrl+O | Projekt, SVG, PDF lub plik Illustratora w nowej karcie; plik DXF, LightBurn lub UGS jest importowany. |
| **Otwórz ostatnie** | | Ostatnie 10 plików; **Wyczyść listę** opróżnia listę. |
| **Zapisz** | Ctrl+S | Zapisuje projekt jako `.cre`. |
| **Zapisz jako…** | Ctrl+Shift+S | Zapisuje go pod nową nazwą. |
| **Informacje o projekcie…** | | Plik, jego rozmiar i czasy, twórca, współtwórcy i edycje. Zobacz [Plik projektu](Plik-projektu). |
| **Ustawienia strony…** | | Rozmiar strony. Zobacz [Strona i warstwy](Strona-i-warstwy). |
| **Importuj → …** | Ctrl+I dla SVG | Zobacz [Import i eksport](Import-i-eksport). **Generuj kształt…** uruchamia generatory wtyczek. |
| **Eksportuj → …** | | Zobacz [Import i eksport](Import-i-eksport). |
| **Zakończ** | Ctrl+Q | Zamyka program; najpierw pyta o każdy rysunek z niezapisaną pracą. |

**Drukuj…** (Ctrl+P) drukuje projekt na drukarce papierowej albo zapisuje go jako PDF.

## Edycja

**Cofnij** (Ctrl+Z), **Ponów** (Ctrl+Y), **Kopiuj** (Ctrl+C), **Wklej** (Ctrl+V), **Powiel** (Ctrl+D), **Usuń** (Del), **Zaznacz wszystko** (Ctrl+A).

## Wstawianie

Narzędzia kładące nowe obiekty na stronie, potem **Generuj kształt…** i **Cliparty z internetu…**. Nowe kształty trafiają na używaną warstwę.

## Rozmieść

Te same polecenia są w menu kształtu pod prawym przyciskiem; opisuje je strona [Narzędzia projektowe](Narzedzia-projektowe).

* Wyrównywanie, **Wyśrodkuj na stole** (środek strony), **Wyśrodkuj względem siebie**
* **Odbij w poziomie**, **Obróć 90° w prawo** i pozostałe odbicia oraz obroty
* **Grupuj** (Ctrl+G), **Rozgrupuj** (Ctrl+Shift+G / Ctrl+U), **Zablokuj** (Ctrl+L), **Odblokuj** (Ctrl+Shift+L), **Przesuń na wierzch**, **Przesuń na spód**
* **Edytuj węzły** (N), **Zamień na ścieżkę**
* **Suma**, **Część wspólna**, **Odejmij**, **Różnica symetryczna**, **Przesuń obrys…**, **Zaokrąglij rogi…**, **Zamień na krzywe**
* **Połącz ścieżki automatycznie…**, **Zamknij ścieżkę z tolerancją…**, **Narożniki dogbone / T-bone…**
* **Tablica siatkowa…**, **Tablica kołowa…**, **Kopiuj wzdłuż ścieżki…**, **Tekst na ścieżce…**
* **Przytnij kształtem…**, **Usuń duplikaty**, **Rozdziel**, **Uprość…**
* **Tekst seryjny…**, **Kod kreskowy / QR…**, **Rozmieść kształty (nesting)…**, **Pomiar…**
* **Dostosuj obraz…**, **Edytuj obraz…** (edytor zdjęć), **Wektoryzacja obrazu…**
* **Obrysuj w stylu…**: zaznaczony obraz narysowany na nowo liniami w jednym z 21 stylów ([Obrysuj w stylu](Obrys-w-stylu)).
* **Wielokąty geometryczne…**: zaznaczony obraz jako geometryczne wielokąty z odstępem między nimi (okno obrysu w stylu na tym stylu).
* **Zamień na obraz…**: zaznaczone kształty jako jeden obraz.

## Widok

**Siatka**, **Przyciągaj do siatki**, **Przyciągaj do obiektów**, **Powiększ** (Ctrl++), **Pomniejsz** (Ctrl+-), **Dopasuj stół do okna** (Ctrl+Shift+0, cała strona), **Dopasuj do wszystkich obiektów** (Ctrl+Shift+9), **Automatycznie dopasuj obszar roboczy do okna**, **Podziel widok: obok siebie**, **Podziel widok: jeden nad drugim**, **Jeden widok**, **Obraz w tle…**.

## Ustawienia

| Pozycja | Co robi |
|---|---|
| **Opcje widoku…** | Siatka, kolory obszaru roboczego, grubość linii, **Pokaż nazwy warstw**. |
| **Opcje programu…** | **Szukaj nowszej wersji przy uruchamianiu programu** (domyślnie włączone) oraz **serwer WWW i API**: strona z projektem (SVG nadążający za rysunkiem) i API pod `http://localhost:8768` (domyślnie wyłączone; port, dostęp z innych komputerów sieci i fraza dostępu, na początku `BaseCreator`, o którą przeglądarka pyta z dowolną nazwą użytkownika). Pozostałe programy mają ten sam serwer na portach 8765 (LightCreator), 8766 (MillCreator) i 8767 (PenCreator). Pod nim **serwer MCP** (domyślnie włączony): asystenci AI mogą rysować przez `basecreator --mcp`, zob. [Asystenci AI (MCP)](Asystenci-AI). |
| **Wtyczki…** | Zobacz [Wtyczki](Wtyczki). |
| **Język** | 38 języków. |
| **Schemat kolorów** | 18 schematów kolorów oraz dwa świąteczne w okolicach Bożego Narodzenia, Nowego Roku, Halloween, Wielkanocy i Chińskiego Nowego Roku. |

## Pomoc

**Krótki przewodnik** (F1), przewodnik w programie. **Strona projektu na GitHubie**, **Pobierz kopię zapasową…** i **Przywróć z kopii zapasowej…** (zobacz [Ustawienia i pliki](Ustawienia-i-pliki)), **Sprawdź aktualizacje…**, **O programie**.
