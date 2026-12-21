🌐 [English](Design-Tools) · **Polski** · [简体中文](Design-Tools-ZH) · [한국어](Design-Tools-KO)

# Narzędzia projektowe

BaseCreator edytuje kształty tymi samymi narzędziami co LightCreator, MillCreator i PenCreator. Klawisze są na stronie [Skróty klawiszowe](Skroty-klawiszowe), a menu na stronie [Menu](Menu).

## Rysowanie

Paleta po lewej ma **Zaznaczanie (V)**, **Edycja węzłów (N)**, **Prostokąt (R)**, **Elipsa (E)**, **Trójkąt (Y)**, **Gwiazda (S)**, **Wielokąt (G)**, **Serce (K)**, **Spirala (I)**, **Linia (L)**, **Linia łamana / pióro (P)**, **Tekst (T)**, **Przesuwanie widoku (H)**, **Powiększ (Z)** i **Pomniejsz (X)**. Narzędzia wstawiające obiekty są też w menu **Wstawianie**, razem z **Generuj kształt…** (generatory wtyczek) i **Cliparty z internetu…**.

## Tekst

Wybierz **Tekst (T)** i kliknij na obszarze roboczym: miga tam kursor, a to, co piszesz, pojawia się od razu w tym miejscu; działają klawisze pola tekstowego (strzałki, Shift zaznacza, kopiowanie i wklejanie, Enter zaczyna nowy wiersz). Obok otwiera się karta **Właściwości** z czcionką, rozmiarem, pogrubieniem i kursywą, odstępami między literami i wierszami, łukiem i wyrównaniem; tam też można zmienić treść. Kliknięcie między literami przenosi kursor, a przeciągnięcie po nich je zaznacza. Po skasowaniu ostatniej litery kursor czeka na nowe; tekst bez liter znika, gdy wybierzesz inne narzędzie. *Esc* kończy pisanie, a podwójne kliknięcie tekstu narzędziem zaznaczania otwiera go ponownie. **Zamień na krzywe** robi z tekstu kształty, których węzły można edytować. Nowy tekst bierze ustawienia ostatnio zmienianego. Prawy przycisk na tekście daje **Podziel na linie**, **Podziel na wyrazy** i **Podziel na litery**: każda linia, wyraz lub litera staje się osobnym polem tekstowym w tym samym miejscu, z tą samą czcionką, warstwą i grupą (spacje i końce linii są pomijane; litery wygiętego tekstu idą po jego łuku).

## Edycja

* **Prawy przycisk myszy** na kształcie otwiera jego menu: kopiowanie, grupowanie, blokowanie, odbicia i obroty o 90°, podmenu **Rozmieść** i operacji na kształtach, a dla obrazu **Dostosuj obraz…** i **Wektoryzacja obrazu…**. Pozycje niepasujące do zaznaczenia są szare.
* **Dwa razy Esc** (w ciągu pół sekundy) wraca do **Zaznaczanie (V)**.
* **Cofnij** pamięta do 100 kroków dla każdego rysunku.

## Operacje na kształtach

**Suma**, **Część wspólna**, **Odejmij** i **Różnica symetryczna** łączą zamknięte kształty. **Przesuń obrys…** robi większy lub mniejszy obrys, **Zaokrąglij rogi…** zaokrągla narożniki, **Zamień na krzywe** daje krzywe zamiast linii, a **Zamień na ścieżkę** robi ścieżkę z prostokąta lub gwiazdy, aby można było edytować jej węzły.

## Układanie i kopiowanie

Wszystko to jest w menu **Rozmieść**:

* **Połącz ścieżki automatycznie…** łączy otwarte ścieżki, których końce są bliżej niż tolerancja; **Zamknij ścieżkę z tolerancją…** zamyka te, których oba końce są tak blisko. **Narożniki dogbone / T-bone…** dodaje wycięcie w ostrych narożnikach kształtów, które będą frezowane.
* **Tablica siatkowa…** kopiuje w wierszach i kolumnach. **Tablica kołowa…** układa kopie wokół środka zaznaczenia. Powstaje najwyżej 2000 kopii.
* **Kopiuj wzdłuż ścieżki…**: zaznacz kształty, a ścieżkę **na końcu**. **Tekst na ścieżce…**: zaznacz tekst, a ścieżkę na końcu; potem są to obrysy, nie tekst.
* **Przytnij kształtem…**: zaznacz linie, a zamknięty kształt **na końcu**. **Usuń duplikaty** kasuje kształty o tym samym obrysie na tej samej warstwie. **Rozdziel** robi osobny kształt z każdego obrysu. **Uprość…** usuwa punkty leżące w granicach tolerancji od linii.
* **Tekst seryjny…**: tekst jest kopiowany z rosnącym `{n}` albo, z plikiem CSV, raz dla każdego wiersza. **Kod kreskowy / QR…** wstawia kod jako obrysy na używaną warstwę.
* **Rozmieść kształty (nesting)…** układa zaznaczone kształty w rzędach według ich prostokątów, nie obrysów. **Pomiar…** pokazuje rozmiar, położenie, pole i długość zaznaczenia, a dla dwóch kształtów odległości między nimi.
* **Wygnij w łuk**: w łuk do góry albo w dół (uśmiech), od lekkiego wygięcia do pełnego koła, można wygiąć wszystko: tekst, kształt, obrazek, grupę albo kilka obiektów razem. Przeciągnij **okrągły uchwyt pod zaznaczeniem** w górę albo w dół: obszar roboczy pokazuje wynik i kąt, *Shift* zmienia kąt co 15°, *Esc* zostawia wszystko bez zmian, a podwójne kliknięcie uchwytu prostuje. Ten sam łuk ustawisz suwakiem we *Właściwości → Łuk* (0° to prosto) albo kątem lub promieniem w oknie **Wygnij w łuk…** (menu *Rozmieść*, prawa belka, menu prawego przycisku). Linia w środku zachowuje długość. Tekst zaznaczony sam **pozostaje tekstem**: jego treść, czcionkę i łuk można później zmienić. Pozostałe obiekty są wyginane razem jako całość i stają się krzywymi (obrazek pozostaje obrazkiem), ale projekt pamięta, czym były: łuk można zmienić w każdej chwili, także po przesunięciu, obróceniu i zapisaniu, a 0° przywraca pierwotne obiekty. Po edycji węzłów wygiętego kształtu albo samego wygiętego obrazka to on staje się nowym oryginałem. Obiekty zablokowane i obszary zagnieżdżania są pomijane. Starsza wersja programu pokaże wygięty tekst prosto, a pozostałe obiekty zostawi wygięte. **Uchwyt z prawej strony zaznaczenia** wygina je dodatkowo w lewo albo w prawo. Oba łuki działają razem, każdy ma własny kąt (↕ i ↔ we *Właściwościach*, dwa wiersze w oknie), a zmiana jednego nie rusza drugiego; podwójne kliknięcie uchwytu usuwa jego łuk. Uchwyty obracają się z obróconym tekstem, więc każdy przeciąga się w stronę, w którą wskazuje.
* **Grupy w grupach**: *Rozmieść → Grupuj* (Ctrl+G) łączy też grupy, do 30 jedna w drugiej, a **Rozgrupuj** (Ctrl+Shift+G / Ctrl+U) rozdziela tylko grupę utworzoną jako ostatnią: to, co było zgrupowane wcześniej, zostaje zgrupowane. Gdy zaznaczysz lub utworzysz grupę, prawy panel przełącza się na kartę **Grupy** z drzewem jej grup; po odznaczeniu wraca karta, która była widoczna wcześniej (inna karta wybrana w międzyczasie zostaje). Kliknięcie w niej grupy lub obiektu zaznacza na obszarze roboczym tylko ten element; można go przesuwać, obracać i zmieniać, mimo że należy do grupy. Ctrl lub Shift dodaje do zaznaczenia, a strzałka zwija grupę. Dwukrotne kliknięcie grupy (albo ołówek) pozwala ją nazwać. *Rozgrupuj* z jednym obiektem wybranym w drzewie wyjmuje go z grupy, w której leży.
* **Obszary grupowania** (Nesting areas): prawy przycisk myszy na prostokącie → **Zamień w obszar grupowania** robi z niego miejsce do upakowania kształtów. Jest rysowany zieloną przerywaną linią z numerem (*Obszar grupowania 1*, *2*… w kolejności utworzenia) i nigdy nie jest wypalany, frezowany ani rysowany, obrysowywany ramką, eksportowany ani drukowany. Zaznacz kształty i kliknij **Upakuj w obszarze grupowania** na dole prawej belki (także w menu *Rozmieść* i w menu podręcznym): zmieści się tam jak najwięcej z nich, według prawdziwych obrysów, z ominięciem tego, co już tam leży, z *Odstępem* z **Rozmieść kształty (nesting)…**. Jeśli dzięki temu zmieści się ich więcej, są obracane w lewo lub w prawo o dowolny kąt; *Obracanie* w **Rozmieść kształty (nesting)…** pozwala to ograniczyć do ćwierci obrotu albo wyłączyć (materiał ze słojami). Reszta zostaje zaznaczona na swoim miejscu. Gdy obszarów jest kilka, okno pyta, który wypełnić (obszar pod myszą jest podświetlony), chyba że obszar jest zaznaczony razem z kształtami. **Przywróć prostokąt** w tym samym menu podręcznym zamienia go z powrotem w zwykły prostokąt.

## Obrazy

**Plik → Importuj → Importuj obraz…** albo upuszczenie obrazu na okno otwiera okno importu. **Dostosuj obraz…** zmienia obraz na stronie, a **Wektoryzacja obrazu…** zamienia jego ciemne lub jasne obszary w obrysy. Obrazy nie mają własnych obrysów, więc eksport pomija je, dopóki nie zostaną zwektoryzowane.

**Edytuj obraz…** (w menu Rozmieść, w menu prawego przycisku myszy i pod pomarańczowym przyciskiem karty **Style obrazu**) otwiera edytor zdjęć zaznaczonego obrazu: **pędzel**, **gumkę** (maluje bielą, jak nietknięty materiał), **klonowanie** (Ctrl+klik, na Macu Cmd+klik, w miejscu, z którego kopiować, potem malowanie) i **wypełnienie** obszaru podobnych szarości wokół kliknięcia. Kolory to tylko szarości. Rozmiar, twardość i krycie pędzla oraz tolerancję wypełnienia ustawia się w kolumnie po lewej; Cofnij i Ponów przechodzą wstecz i naprzód. Kółko powiększa, prawy lub środkowy przycisk przesuwa obraz. Nic w rysunku się nie zmienia do kliknięcia **Zastosuj**.

**Zamień na obraz…** (zaznaczone kształty, bez obrazów) robi z nich jeden obraz. Okno pokazuje podgląd, rozdzielczość (DPI) i rozmiar obrazu, to, czy zamknięte kształty są wypełnione, i grubość linii. **Usuń potem obiekty** usuwa kształty, gdy obraz jest gotowy; **Ukryj obiekty** pomija ich obrysy tylko w podglądzie. Obraz trafia w miejsce kształtów, na warstwę bez innych kształtów (warstwę kształtów, gdy są usuwane, warstwę z obrazami albo pustą).

**Ukryj obraz** w oknach **Wektoryzacja obrazu** i **Obrysuj w stylu** pokazuje w podglądzie sam wynik, bez obrazu pod spodem. Wynik to grupa, w której każda zamknięta linia jest osobnym obiektem; **Rozgrupuj** je uwalnia, a otwór pozostaje otworem, dopóki jest w grupie ze swoim obrysem. W oknie **Wektoryzacja obrazu** przycisk **Auto** pod **Progiem** ustawia próg w połowie między tłem a kształtami, a **Wygładzenie** (0–10) usuwa falowanie konturów i zostawia ostre rogi; 0 je wyłącza. Kontur biegnie między pikselami, tam gdzie wskazują go odcienie szarości na brzegu. Aby dostać kontur dokładnie po bokach pikseli, ustaw **Upraszczanie** i **Wygładzenie** na 0 i odznacz **Gładkie krzywe**.

**Rozmieść → Obrysuj w stylu…** rysuje obraz na nowo liniami w jednym z 21 stylów (wężyki, spirala, puentylizm, kreskowanie, linie przepływu, jedna ciągła linia…): zobacz [Obrysuj w stylu](Obrys-w-stylu).

**Widok → Obraz w tle…** kładzie zdjęcie lub skan pod rysunkiem, aby rysować po nim.

## Galeria clipartów

Karta **Clipart** ma gotowe obrazki w galerii wspólnej z innymi programami; **Wstawianie → Cliparty z internetu…** szuka darmowych obrazków w internecie.

## Prawy panel

Karty to **Właściwości**, **Warstwy**, **Clipart** i **Opis**. Zobacz [Panele i karty](Panele-i-karty#prawy-panel).

## Linijka, zaznaczenie i pasek węzłów

* **Linijka (M):** narzędzie po **Pomniejsz (X)** w palecie. Przeciągnij od jednego punktu do drugiego albo kliknij dwa punkty: linia nad rysunkiem pokazuje długość, ΔX, ΔY i kąt, w jednostkach programu. Punkt blisko węzła kształtu bierze sam węzeł (w przeciwnym razie siatkę, gdy przyciąganie jest włączone). Kliknięcie prostego odcinka kształtu (boku prostokąta, linii) mierzy ten odcinek. Pomiar zostaje do następnego, **Esc** albo zmiany narzędzia; w rysunku nic się nie zmienia.
* **Prawy przycisk z narzędziem** (kształt, pióro, edycja węzłów, linijka…) działa jak podwójne **Esc**: wraca do **Zaznaczania (V)** bez zaznaczenia; linia rysowana piórem jest najpierw kończona. Przy narzędziu zaznaczania prawy przycisk otwiera menu podręczne jak dotąd.
* **Kilka zaznaczonych obiektów:** oprócz ramki całego zaznaczenia każdy obiekt ma własną cienką, przerywaną ramkę.
* **Pasek węzłów** pokazuje klawisze po nazwach: **Narożnik (C)**, **Na linię (L)**, **Na krzywą (S)**, **Dodaj węzeł (I)**, **Usuń węzeł (D)**, **Zaokrąglij (R)**, **Rozdziel (B)**. Nie ma już **Otwórz / zamknij**: **Rozdziel (B)** otwiera ścieżkę, a zamyka się ją, upuszczając jeden koniec na drugi.
* **Warstwa, która nie jest wykonywana** (z wyłączonym wyjściem), pokazuje swoje obiekty wyblakłe w stronę koloru obszaru roboczego.

* **Obrazy:** wczytywany jest też TIFF (`.tif`, `.tiff`), tak jak PNG, JPEG, BMP, GIF i WebP.

## Wymiary na obszarze roboczym, linijka i menu węzłów

* **Wymiary** (przycisk obok **Ścieżek** na pasku nad obszarem roboczym) pokazuje rysunek jak na rysunku technicznym: szerokość i wysokość całości i każdego obrysu (zewnętrznego i otworów kształtu, każdego osobno) oraz średnice okrągłych, te same nazwane raz (**4 × Ø 6**). W rysunku nic się nie zmienia.
* **Linijka (M)** bierze węzeł kształtu (oznaczony kwadratem), środek odcinka (romb) albo środek okręgu lub elipsy (kółko). Kliknięcie okręgu pokazuje jego promień od środka do klikniętego punktu i średnicę; elipsy oba promienie i promień do punktu; krzywej jej długość, a gdy krzywa jest łukiem okręgu, promień wodzący od środka do klikniętego punktu i jego długość.
* **Edycja węzłów:** prawy klik na węźle albo odcinku otwiera menu z poleceniami paska węzłów; **Gładki** ma klawisz **G**, a promień **Zaokrąglij (R)** stoi za tym przyciskiem.
