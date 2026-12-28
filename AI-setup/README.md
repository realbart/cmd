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

De veiligheidskopie bevat de volledige projectmap inclusief `.git` en staat
onder `${XDG_STATE_HOME:-$HOME/.local/state}/bat-ai/backups/`. Ze beschermt
tegen wijzigingen door de container, maar niet tegen schijfschade: bewaar ook
een onafhankelijke back-up op een ander medium.

Downloads nemen meerdere gigabytes in beslag; tijdens het downloaden wordt
de projectmap niet gemount. Voor CPU-only gebruik je `start cpu`. Bij
GPU-fouten schakelt het script niet stilzwijgend over.

Losse onderdelen zijn beschikbaar als `install gpu|cpu`, `prepare` en
`run gpu|cpu`. Let op: bij `run` moet je zelf vooraf een back-up maken.

## Werking en beperkingen

- De agent krijgt **schrijfrechten voor de hele projectmap**, inclusief
  `.git`. Hij kan bestanden wissen of beschadigen, ook al verbiedt de
  opdracht dat. Andere hostmappen, de thuismap, sleutels en de Podman-socket
  worden niet bewust gemount. Rootless containers zijn geen harde
  veiligheidsgrens; gebruik voor sterkere isolatie een aparte VM.
- De Ollama-API wordt niet op de host gepubliceerd. Beide containers delen
  een intern netwerk. Installeer geen extra containers op dat netwerk.
  Maak geen vertrouwelijke gegevens onderdeel van de projectmap.
- De agent mag zonder vragen werken binnen deze omgeving. De opdracht vraagt
  om kleine stappen, begrensde tests, regressie en voortgangsregistratie.
  Een run stopt na maximaal 12 uur. **Dit is nog geen bewezen meerdaagse
  autonome workflow**: automatische hervatting na herstart, onafhankelijke
  verificatie van acceptatiecriteria en de regressiematrix moeten nog
  gebouwd en getest worden. Controleer voortgang en resultaten zelf.
- Zonder internet kan Cargo ontbrekende crates niet downloaden. Alleen
  reeds aanwezige afhankelijkheden werken; afhankelijkheden veilig
  vooraf beschikbaar maken is nog niet ingericht. Windows- en macOS-tests
  zijn evenmin ingericht.
- OpenCode adviseert minimaal 64k context. Qwen3 4B is klein en zwak voor
  complexe autonome softwareontwikkeling; op deze machine met 4 GB VRAM en
  beperkt RAM kan 64k context te traag zijn, deels naar de CPU uitwijken of
  niet passen. De geheugenlimieten zijn geen garantie tegen alle hinder voor
  andere gebruikers. Bij een fout stopt de run; de GPU-test controleert ook
  of het model daadwerkelijk ten minste deels op de GPU draait.
- Het modelvolume `bat-ai-ollama-models` blijft bewaard voor volgende runs.
  De tijdelijke containers en het interne netwerk worden na een gewone
  beëindiging opgeruimd. Na een harde crash kan handmatige controle met
  `podman ps -a` en `podman network ls` nodig zijn.
- Een online coördinator is niet ingesteld. Die zou projectcontext naar een
  externe aanbieder kunnen sturen en kosten maken; gebruik hem niet met
  vertrouwelijke code. Deze lokale setup laat geen cloudtoegang toe.

De scripts zijn nog niet op deze machine met Podman en NVIDIA CDI
end-to-end getest. Alleen `install` en `start` wijzigen hostpakketten.
