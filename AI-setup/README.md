# Lokale AI-setup voor bat

Open in RustRover de map **cmd**: dat is de projectmap; het product heet
**bat**. Deze setup gebruikt rootless Podman, OpenCode en Ollama. Het model
en de agent draaien tijdens het werk in containers zonder externe
netwerkverbinding. Er wordt geen cloudmodel geconfigureerd.

## Starten op Ubuntu

Voer vanuit de projectmap als gewone gebruiker uit:

```sh
bash AI-setup/setup.sh start gpu
```

Dit installeert zo nodig Podman en de NVIDIA CDI-basiscomponent, configureert
zo nodig de officiële NVIDIA-pakketbron, downloadt de images en het model,
maakt een lokale veiligheidskopie en start de agent. De installatie wijzigt
systeempakketten voor alle gebruikers en kan sudo-autorisatie vereisen.
Het script gebruikt `sudo -A`; bij een gewone terminal is mogelijk een
geconfigureerde `SUDO_ASKPASS` nodig. Voer het script zelf niet uit met sudo.
De NVIDIA-driver moet al werken.

Het script meldt bij elke fase wat het doet en herhaalt de huidige fase
iedere 30 seconden. Tijdens de agentrun kan het script niet zien welke
interne stap het model uitvoert; de melding bewijst alleen dat de run nog
niet is afgelopen, niet dat die voortgang maakt.

De veiligheidskopie bevat de volledige projectmap inclusief `.git` en staat
onder `${XDG_STATE_HOME:-$HOME/.local/state}/bat-ai/backups/`. Ze beschermt
tegen wijzigingen door de container, maar niet tegen schijfschade: bewaar ook
een onafhankelijke back-up op een ander medium.

Downloads nemen meerdere gigabytes in beslag; tijdens het downloaden wordt
de projectmap niet gemount. Voor CPU-only gebruik je `start cpu`. Bij
GPU-fouten schakelt het script niet stilzwijgend over.
De agentimage bevat ripgrep voor offline zoeken. Voor elke run controleert het
script die zoekfunctie zonder netwerk; bouw de image opnieuw met `prepare`
als die controle mislukt. Met Ctrl+C stopt de huidige agentsessie en ruimt
het script de bijbehorende containers op.

Losse onderdelen zijn beschikbaar als `install gpu|cpu`, `prepare` en
`run gpu|cpu`. Let op: bij `run` moet je zelf vooraf een back-up maken.

## Werking en beperkingen

- De agent krijgt **schrijfrechten voor de hele projectmap**, inclusief
  `.git`. Hij kan bestanden wissen of beschadigen, ook al verbiedt de
  opdracht dat. Andere hostmappen, de thuismap, sleutels en de Podman-socket
  worden niet bewust gemount. Rootless containers zijn geen harde
  veiligheidsgrens; gebruik voor sterkere isolatie een aparte VM.
- De Ollama-API wordt niet op de host gepubliceerd. Tijdens het werk delen
  beide containers een netwerknamespace zonder externe netwerkverbinding.
  Maak geen vertrouwelijke gegevens onderdeel van de projectmap.
- De agent mag zonder vragen werken binnen deze omgeving. De opdracht vraagt
  om één kleine stap, begrensde tests, regressie en voortgangsregistratie in
  [PROGRESS.md](../PROGRESS.md). Eerst legt hij de basis van het Rust-project,
  daarna die van client en server, met vroegtijdige integratietests voor
  interactieve shells; commando's komen later aan bod. In het voortgangsbestand
  noteert hij vóór het werk de gekozen stap als bezig en daarna het resultaat.
  Na een voortgangsmelding via `/run/bat-step/status` (`CONTINUE`) start het
  script een nieuwe container en OpenCode-sessie met een leeg tijdelijk HOME;
  `STOP` beëindigt de run en `BLOCKED` meldt een blokkade.
  die leest het voortgangsbestand opnieuw. Het script controleert of dat
  bestand is gewijzigd, niet of de inhoud klopt. Bij een blokkade, ontbrekende
  of ongeldige overdracht, fout of timeout stopt het script. Maximaal 100
  sessies, één uur per sessie en 12 uur per run. De overdracht is een melding
  van het model, geen onafhankelijke verificatie. **Dit is nog geen bewezen
  meerdaagse autonome workflow**:
  automatische hervatting na herstart, onafhankelijke verificatie van
  acceptatiecriteria en de regressiematrix moeten nog gebouwd en getest
  worden. Controleer voortgang en resultaten zelf.
- Zonder internet kan Cargo ontbrekende crates niet downloaden. Alleen
  reeds aanwezige afhankelijkheden werken; afhankelijkheden veilig
  vooraf beschikbaar maken is nog niet ingericht. Windows- en macOS-tests
  zijn evenmin ingericht.
- De opdracht schrijft nu documentatieonderzoek voor, met eventueel
  zoekmachines en Gemini als hulpbron. **Webzoeken en Gemini zijn nog niet
  aangesloten**: de agent heeft geen internet en moet afhankelijk werk
  voorlopig blokkeren. Gemini-antwoorden zijn geen bewijs zonder controle
  van de oorspronkelijke documentatie. Emulators en referentie-VM's zijn
  voor deze fase uitgesteld.
- Ollama adviseert minimaal 64k context voor coding-agents. Dat paste op
  deze machine niet binnen de geheugenlimiet; daarom gebruikt deze setup
  **16k context**, onder de aanbeveling. Grote taken of gesprekken kunnen
  daardoor mislukken of belangrijke context verliezen. Qwen3 4B is bovendien
  klein en zwak voor complexe autonome softwareontwikkeling. Hoewel de
  configuratie `reasoningEffort: none` aanvraagt, is waargenomen dat het
  model toch lang redeneert en toolaanroepen niet betrouwbaar uitvoert.
  Een eenvoudige schrijfactie is apart getest, maar een proef met de eerste
  volledige projectstap is mislukt. Het model
  gebruikt op deze machine zowel GPU als CPU. De geheugenlimieten zijn geen
  garantie tegen alle hinder voor
  andere gebruikers. De run start niet wanneer minder dan 6 GiB RAM
  beschikbaar is; dit is een veiligheidsmarge, geen garantie dat het model
  past. Bij een fout stopt de run; de GPU-test controleert ook of het model
  daadwerkelijk ten minste deels op de GPU draait.
- Het modelvolume `bat-ai-ollama-models` blijft bewaard voor volgende runs.
  De tijdelijke containers worden na een gewone beëindiging opgeruimd.
  Na een harde crash kan handmatige controle met `podman ps -a` nodig zijn.
- Een online coördinator is niet ingesteld. Die zou projectcontext naar een
  externe aanbieder kunnen sturen en kosten maken; gebruik hem niet met
  vertrouwelijke code. Deze lokale setup laat geen cloudtoegang toe.

Podman, NVIDIA CDI, GPU-inferentie met 16k context en offline zoeken zijn op
deze machine gecontroleerd. Een recente proef met een bestandsschrijftool
voltooide niet betrouwbaar; de volledige ontwikkelrun is nog niet end-to-end
geverifieerd. Alleen `install` en `start` wijzigen hostpakketten.
