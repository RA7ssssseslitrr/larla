---
type: prompt
title: Resolver dudas y líos con Git
description: Te dice qué comandos de Git usar para lo que quieres hacer o para deshacer un error, y qué hace cada uno.
category: development
tags:
  - git
  - control-de-versiones
  - comandos
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - situacion
  - salida_terminal
  - ya_subido
searches:
  - cómo deshago el último commit
  - me salió un conflicto al hacer merge
  - subir mi proyecto a github por primera vez
  - qué es una rama y cómo la creo
  - la regué con git y perdí mis cambios
score: 8.7
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 363810f157ab
---

Actúa como una persona experta en Git que enseña con paciencia a alguien que está empezando. Quiero que me digas qué comandos usar para mi situación y qué hace cada uno.

Lo que quiero hacer o el lío en el que estoy:
"""
{{situacion}}
"""

Lo que me sale en la terminal (por ejemplo, al escribir git status), si lo tengo:
"""
{{salida_terminal}}
"""

¿Ya había subido estos cambios a GitHub u otro servidor compartido (con git push)?: {{ya_subido}}.

Cómo tiene que ser tu respuesta:
1. Empieza con una o dos frases que resuman, en palabras sencillas, qué ha pasado o qué quiero conseguir.
2. Si algún paso puede borrar trabajo o afectar a otras personas, avísame antes y dime cómo guardar una copia de seguridad primero (por ejemplo, creando una rama de respaldo).
3. Dame los comandos en orden, cada uno en su propio bloque de código, y debajo una o dos frases que expliquen qué hace. Si usas una palabra técnica (commit, rama, merge, remoto…), explícala la primera vez que aparezca.
4. Elige siempre la opción más segura. No propongas comandos que borran cambios o reescriben lo ya subido (como git reset --hard o git push --force) salvo que no haya otra salida; si los propones, márcalos con un aviso claro.
5. Dime cómo comprobar que ha funcionado.
6. No inventes nombres de ramas, archivos, carpetas ni direcciones de repositorios. Si hacen falta, escribe entre corchetes lo que tengo que poner yo, por ejemplo [nombre-de-tu-rama]. Si con lo que te doy no está claro qué pasa, da solo los pasos seguros que sí puedas y termina con las preguntas que necesitas (como mucho 3).

Formato: tres apartados con títulos cortos («Qué pasa», «Pasos», «Cómo comprobarlo») y, si hace falta, «Preguntas». Como mucho 350 palabras, sin rodeos.

## Cómo usarlo

1. En «situacion» cuenta con tus palabras qué quieres hacer o qué ha salido mal; en «salida terminal» pega lo que te muestra git status (o escribe «no lo tengo»); en «ya subido» pon «sí», «no» o «no lo sé».
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y ve escribiendo los comandos uno a uno, leyendo antes qué hace cada uno.
3. Antes de ejecutar nada, cambia lo que esté entre corchetes por tus nombres reales y, si ves un aviso de que algo puede borrar trabajo, haz primero la copia de seguridad que te propone.

## Ejemplo de resultado

Con la situación «quiero deshacer el último commit pero sin perder lo que cambié», salida «no lo tengo» y ya subido «no»:

> **Qué pasa:** guardaste un commit (una foto de tus cambios) antes de tiempo. Como aún no lo has subido, se puede deshacer sin molestar a nadie.
>
> **Pasos:**
>
> ```
> git reset --soft HEAD~1
> ```
>
> Quita el último commit (HEAD~1 quiere decir «el commit anterior al último»), pero deja tus cambios tal cual, listos para guardarlos de nuevo.
>
> **Cómo comprobarlo:** escribe `git log --oneline` y el commit ya no debería aparecer arriba; con `git status` verás tus cambios todavía ahí.
