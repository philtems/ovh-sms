# OVH SMS User Manual

## English

### Introduction

OVH SMS is a command-line application that sends SMS messages via the OVH http2sms API. It reads the message content from standard input (stdin) and accepts various parameters to control the sending process.

### Installation

Compile the application using Cargo:

bash

cargo build \--release

The binary will be located at *target/release/ovh-sms*.

### Usage

bash

ovh-sms \[OPTIONS\] \--account \<ACCOUNT\> \--login \<LOGIN\> \--password \<PASSWORD\> \--to \<TO\>

Provide the message via stdin:

bash

echo \"Your message here\" \| ovh-sms \--account sms-xx11111-1 \--login user \--password pass \--to +33612345678

### Required Parameters

-   *\--account, -a*: SMS account identifier (e.g., *sms-xx11111-1*). Can also be set via environment variable *OVH_SMS_ACCOUNT*.
-   *\--login, -l*: SMS user login. Can also be set via *OVH_SMS_LOGIN*.
-   *\--password, -p*: SMS user password. Can also be set via *OVH_SMS_PASSWORD*.
-   *\--to, -t*: Recipient phone number(s) in international format (e.g., *0033612345678* or *+33612345678*). For multiple recipients, use commas: *\--to +33612345678,+33698765432*.

### Optional Parameters

-   *\--from, -f*: Sender name (must be pre-declared on your OVH account).
-   *\--format*: Response format: *text* (default), *json*, or *xml*.
-   *\--deferred*: Deferred sending date in format *hhmmjjMMAAAA* (e.g., *125025112019* for 12:50 on 25/11/2019).
-   *\--class*: SMS class (0--3).
-   *\--sms-coding*: Force encoding: *1* = 7bit, *2* = Unicode. Auto-detected if omitted.
-   *\--no-stop*: Do not append a STOP message (for non-commercial SMS).
-   *\--tag*: Custom tag (max 20 characters, alphanumeric, underscore, hyphen).
-   *\--sender-for-response*: Use short sender with response capability (ignores *\--from*).

### Environment Variables

-   *OVH_SMS_ACCOUNT*: Account identifier
-   *OVH_SMS_LOGIN*: User login
-   *OVH_SMS_PASSWORD*: User password

### Examples

**Basic commercial SMS:**

bash

echo \"Hello, this is a commercial SMS. Reply STOP to opt out.\" \| \\

ovh-sms \--account sms-xx11111-1 \--login mylogin \--password mypass \\

\--from \"MyCompany\" \--to +33612345678

**Non-commercial SMS without STOP:**

bash

echo \"Your appointment is confirmed.\" \| \\

ovh-sms \--account sms-xx11111-1 \--login mylogin \--password mypass \\

\--from \"Doctor\" \--to +33612345678 \--no-stop

**Sending to multiple recipients in JSON format:**

bash

echo \"Meeting at 3 PM\" \| \\

ovh-sms \--account sms-xx11111-1 \--login mylogin \--password mypass \\

\--from \"Office\" \--to +33612345678,+33698765432 \--format json

**Deferred Unicode message:**

bash

echo \"Bonjour 世界\" \| \\

ovh-sms \--account sms-xx11111-1 \--login mylogin \--password mypass \\

\--from \"News\" \--to +33612345678 \--deferred 143025112025 \--sms-coding 2

**Using environment variables:**

bash

export OVH_SMS_ACCOUNT=\"sms-xx11111-1\"

export OVH_SMS_LOGIN=\"mylogin\"

export OVH_SMS_PASSWORD=\"mypass\"

echo \"Hello\" \| ovh-sms \--to +33612345678 \--from \"Sender\"

### SMS Length Limits

-   7bit encoding: 160 characters per SMS (149 with STOP)
-   Unicode encoding: 70 characters per SMS (59 with STOP)
-   Multi-part SMS: 153 characters per part (7bit) or 70 per part (Unicode)

The application automatically splits long messages and displays a warning if a commercial message exceeds one SMS.

### Response Handling

-   **text**: Displays success/credit remaining/IDs, or error reason.
-   **json/xml**: Outputs raw API response.

### Exit Codes

-   *0*: Success
-   *1*: Error (authentication, invalid parameters, API failure, etc.)

## 

## 

## Français

### Introduction

OVH SMS est une application en ligne de commande qui envoie des SMS via l\'API http2sms d\'OVH. Elle lit le message depuis l\'entrée standard (stdin) et accepte divers paramètres.

### Installation

Compilez avec Cargo :

bash

cargo build \--release

### Utilisation

bash

ovh-sms \[OPTIONS\] \--account \<COMPTE\> \--login \<LOGIN\> \--password \<MOTDEPASSE\> \--to \<DESTINATAIRE\>

Fournissez le message via stdin :

bash

echo \"Votre message ici\" \| ovh-sms \--account sms-xx11111-1 \--login utilisateur \--password motdepasse \--to +33612345678

### Paramètres obligatoires

-   *\--account, -a* : Identifiant du compte SMS. Variable d\'environnement *OVH_SMS_ACCOUNT*.
-   *\--login, -l* : Login utilisateur. Variable d\'environnement *OVH_SMS_LOGIN*.
-   *\--password, -p* : Mot de passe. Variable d\'environnement *OVH_SMS_PASSWORD*.
-   *\--to, -t* : Destinataire(s) au format international (*0033612345678* ou *+33612345678*). Multiples séparés par des virgules.

### Paramètres optionnels

-   *\--from, -f* : Nom de l\'expéditeur (déclaré sur votre compte OVH).
-   *\--format* : Format de réponse : *text* (défaut), *json*, *xml*.
-   *\--deferred* : Envoi différé au format *hhmmjjMMAAAA* (ex: *125025112019*).
-   *\--class* : Classe du SMS (0--3).
-   *\--sms-coding* : Forcer l\'encodage : *1*=7bits, *2*=Unicode. Auto-détecté sinon.
-   *\--no-stop* : Ne pas ajouter de message STOP (SMS non commercial).
-   *\--tag* : Tag personnalisé (max 20 caractères alphanumériques, tiret bas ou haut).
-   *\--sender-for-response* : Utilise un expéditeur court avec réponse (ignore *\--from*).

### Exemples

**SMS commercial :**

bash

echo \"Offre spéciale ! STOP pour vous désabonner.\" \| \\

ovh-sms \--account sms-xx11111-1 \--login monlogin \--password monpass \\

\--from \"MaSociete\" \--to +33612345678

**SMS non commercial :**

bash

echo \"Rendez-vous confirmé.\" \| \\

ovh-sms \--account sms-xx11111-1 \--login monlogin \--password monpass \\

\--from \"Docteur\" \--to +33612345678 \--no-stop

**Plusieurs destinataires en JSON :**

bash

echo \"Réunion à 15h\" \| \\

ovh-sms \--account sms-xx11111-1 \--login monlogin \--password monpass \\

\--from \"Bureau\" \--to +33612345678,+33698765432 \--format json

### Limites de longueur

-   7bits : 160 caractères/SMS (149 avec STOP)
-   Unicode : 70 caractères/SMS (59 avec STOP)
-   SMS multiples : 153 (7bits) ou 70 (Unicode) par partie

### Codes de sortie

-   *0* : Succès
-   *1* : Erreur

## 

## Deutsch

### Einführung

OVH SMS ist eine CLI-Anwendung zum Senden von SMS über die OVH http2sms-API. Die Nachricht wird von der Standardeingabe gelesen.

### Installation

Kompilieren mit Cargo:

bash

cargo build \--release

### Verwendung

bash

ovh-sms \[OPTIONEN\] \--account \<KONTO\> \--login \<BENUTZER\> \--password \<PASSWORT\> \--to \<EMPFÄNGER\>

Nachricht über stdin:

bash

echo \"Ihre Nachricht\" \| ovh-sms \--account sms-xx11111-1 \--login benutzer \--password pass \--to +49123456789

### Erforderliche Parameter

-   *\--account, -a* : SMS-Konto-ID. Auch als *OVH_SMS_ACCOUNT*.
-   *\--login, -l* : Benutzername. Auch als *OVH_SMS_LOGIN*.
-   *\--password, -p* : Passwort. Auch als *OVH_SMS_PASSWORD*.
-   *\--to, -t* : Empfänger im internationalen Format (z.B. *0049123456789* oder *+49123456789*). Mehrere durch Kommas getrennt.

### Optionale Parameter

-   *\--from, -f* : Absendername (auf OVH-Konto hinterlegt).
-   *\--format* : Antwortformat: *text* (Standard), *json*, *xml*.
-   *\--deferred* : Verzögerter Versand im Format *hhmmjjMMAAAA*.
-   *\--class* : SMS-Klasse (0--3).
-   *\--sms-coding* : Erzwingt Kodierung: *1*=7bit, *2*=Unicode. Auto-Erkennung sonst.
-   *\--no-stop* : Keine STOP-Nachricht anhängen (nicht-kommerzielle SMS).
-   *\--tag* : Benutzerdefiniertes Tag (max. 20 Zeichen, alphanumerisch, Unterstrich, Bindestrich).
-   *\--sender-for-response* : Kurzcode mit Antwortfunktion (ignoriert *\--from*).

### Beispiele

**Kommerzielle SMS:**

bash

echo \"Sonderangebot! Antworten Sie mit STOP.\" \| \\

ovh-sms \--account sms-xx11111-1 \--login meinlogin \--password meinpass \\

\--from \"MeineFirma\" \--to +49123456789

**Nicht-kommerzielle SMS:**

bash

echo \"Ihr Termin ist bestätigt.\" \| \\

ovh-sms \--account sms-xx11111-1 \--login meinlogin \--password meinpass \\

\--from \"Arzt\" \--to +49123456789 \--no-stop

### Längengrenzen

-   7bit: 160 Zeichen/SMS (149 mit STOP)
-   Unicode: 70 Zeichen/SMS (59 mit STOP)

### Exit-Codes

-   *0* : Erfolg
-   *1* : Fehler

## 

## 

## Español

### Introducción

OVH SMS es una aplicación de línea de comandos que envía SMS mediante la API http2sms de OVH. Lee el mensaje desde la entrada estándar.

### Instalación

Compile con Cargo:

bash

cargo build \--release

### Uso

bash

ovh-sms \[OPCIONES\] \--account \<CUENTA\> \--login \<LOGIN\> \--password \<CONTRASEÑA\> \--to \<DESTINATARIO\>

Mensaje por stdin:

bash

echo \"Su mensaje aquí\" \| ovh-sms \--account sms-xx11111-1 \--login usuario \--password clave \--to +34612345678

### Parámetros obligatorios

-   *\--account, -a* : Identificador de cuenta SMS. También *OVH_SMS_ACCOUNT*.
-   *\--login, -l* : Usuario. También *OVH_SMS_LOGIN*.
-   *\--password, -p* : Contraseña. También *OVH_SMS_PASSWORD*.
-   *\--to, -t* : Destinatario(s) en formato internacional (*0034612345678* o *+34612345678*). Múltiples separados por comas.

### Parámetros opcionales

-   *\--from, -f* : Nombre del remitente (declarado en su cuenta OVH).
-   *\--format* : Formato de respuesta: *text* (defecto), *json*, *xml*.
-   *\--deferred* : Envío diferido en formato *hhmmjjMMAAAA*.
-   *\--class* : Clase SMS (0--3).
-   *\--sms-coding* : Forzar codificación: *1*=7bit, *2*=Unicode. Auto-detectado si se omite.
-   *\--no-stop* : No añadir mensaje STOP (SMS no comercial).
-   *\--tag* : Etiqueta personalizada (máx. 20 caracteres alfanuméricos, guión bajo o medio).
-   *\--sender-for-response* : Usar remitente corto con respuesta (ignora *\--from*).

### Ejemplos

**SMS comercial:**

bash

echo \"Oferta especial. Responda STOP para darse de baja.\" \| \\

ovh-sms \--account sms-xx11111-1 \--login miusuario \--password miclave \\

\--from \"MiEmpresa\" \--to +34612345678

**SMS no comercial:**

bash

echo \"Su cita está confirmada.\" \| \\

ovh-sms \--account sms-xx11111-1 \--login miusuario \--password miclave \\

\--from \"Doctor\" \--to +34612345678 \--no-stop

### Límites de longitud

-   7bit: 160 caracteres/SMS (149 con STOP)
-   Unicode: 70 caracteres/SMS (59 con STOP)

### Códigos de salida

-   *0* : Éxito
-   *1* : Error

## 

## Italiano

### Introduzione

OVH SMS è un\'applicazione a riga di comando che invia SMS tramite l\'API http2sms di OVH. Legge il messaggio dall\'input standard.

### Installazione

Compilare con Cargo:

bash

cargo build \--release

### Utilizzo

bash

ovh-sms \[OPZIONI\] \--account \<ACCOUNT\> \--login \<LOGIN\> \--password \<PASSWORD\> \--to \<DESTINATARIO\>

Messaggio tramite stdin:

bash

echo \"Il tuo messaggio qui\" \| ovh-sms \--account sms-xx11111-1 \--login utente \--password password \--to +393391234567

### Parametri obbligatori

-   *\--account, -a* : Identificativo account SMS. Anche *OVH_SMS_ACCOUNT*.
-   *\--login, -l* : Login utente. Anche *OVH_SMS_LOGIN*.
-   *\--password, -p* : Password. Anche *OVH_SMS_PASSWORD*.
-   *\--to, -t* : Destinatario(i) in formato internazionale (*00393391234567* o *+393391234567*). Multipli separati da virgole.

### Parametri opzionali

-   *\--from, -f* : Nome del mittente (dichiarato sul tuo account OVH).
-   *\--format* : Formato risposta: *text* (default), *json*, *xml*.
-   *\--deferred* : Invio differito nel formato *hhmmggMMAAAA*.
-   *\--class* : Classe SMS (0--3).
-   *\--sms-coding* : Forza codifica: *1*=7bit, *2*=Unicode. Auto-rilevato altrimenti.
-   *\--no-stop* : Non aggiungere messaggio STOP (SMS non commerciale).
-   *\--tag* : Etichetta personalizzata (max 20 caratteri alfanumerici, trattino basso o medio).
-   *\--sender-for-response* : Usa mittente corto con risposta (ignora *\--from*).

### Esempi

**SMS commerciale:**

bash

echo \"Offerta speciale! Rispondi STOP per disdire.\" \| \\

ovh-sms \--account sms-xx11111-1 \--login miologin \--password miapassword \\

\--from \"LaMiaAzienda\" \--to +393391234567

**SMS non commerciale:**

bash

echo \"Il tuo appuntamento è confermato.\" \| \\

ovh-sms \--account sms-xx11111-1 \--login miologin \--password miapassword \\

\--from \"Dottore\" \--to +393391234567 \--no-stop

### Limiti di lunghezza

-   7bit: 160 caratteri/SMS (149 con STOP)
-   Unicode: 70 caratteri/SMS (59 con STOP)

### Codici di uscita

-   *0* : Successo
-   *1* : Errore

## 

## Magyar

### Bevezetés

Az OVH SMS egy parancssori alkalmazás SMS-ek küldésére az OVH http2sms API-ján keresztül. Az üzenetet a szabványos bemenetről (stdin) olvassa.

### Telepítés

Fordítsa le Cargoval:

bash

cargo build \--release

### Használat

bash

ovh-sms \[OPCIÓK\] \--account \<FIÓK\> \--login \<BEJELENTKEZÉS\> \--password \<JELSZÓ\> \--to \<CÍMZETT\>

Üzenet a stdin-en keresztül:

bash

echo \"Az üzenet szövege\" \| ovh-sms \--account sms-xx11111-1 \--login felhasznalo \--password jelszo \--to +36301234567

### Kötelező paraméterek

-   *\--account, -a* : SMS fiók azonosítója. Környezeti változó: *OVH_SMS_ACCOUNT*.
-   *\--login, -l* : Felhasználói login. Környezeti változó: *OVH_SMS_LOGIN*.
-   *\--password, -p* : Jelszó. Környezeti változó: *OVH_SMS_PASSWORD*.
-   *\--to, -t* : Címzett(ek) nemzetközi formátumban (*0036301234567* vagy *+36301234567*). Több címzett vesszővel elválasztva.

### Opcionális paraméterek

-   *\--from, -f* : Feladó neve (előre deklarálva az OVH fiókban).
-   *\--format* : Válasz formátuma: *text* (alapértelmezett), *json*, *xml*.
-   *\--deferred* : Halasztott küldés dátuma *óóppnnHHHHAA* formátumban.
-   *\--class* : SMS osztálya (0--3).
-   *\--sms-coding* : Kódolás kényszerítése: *1*=7bit, *2*=Unicode. Egyébként automatikus.
-   *\--no-stop* : Ne fűzzön hozzá STOP üzenetet (nem kereskedelmi SMS).
-   *\--tag* : Egyéni címke (max 20 karakter, alfanumerikus, aláhúzás, kötőjel).
-   *\--sender-for-response* : Rövid feladó válaszlehetőséggel (figyelmen kívül hagyja a *\--from*-ot).

### Példák

**Kereskedelmi SMS:**

bash

echo \"Akciós ajánlat! Válasz STOP a leiratkozáshoz.\" \| \\

ovh-sms \--account sms-xx11111-1 \--login azEnLoginom \--password azEnJelszavam \\

\--from \"Cegem\" \--to +36301234567

**Nem kereskedelmi SMS:**

bash

echo \"Időpontja megerősítve.\" \| \\

ovh-sms \--account sms-xx11111-1 \--login azEnLoginom \--password azEnJelszavam \\

\--from \"Doktor\" \--to +36301234567 \--no-stop

### Hosszúsági korlátok

-   7bit kódolás: 160 karakter/SMS (149 STOP-pal)
-   Unicode: 70 karakter/SMS (59 STOP-pal)

### Kilépési kódok

-   *0* : Sikeres
-   *1* : Hiba
