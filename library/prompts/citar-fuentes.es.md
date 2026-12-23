---
type: prompt
title: Que la IA cite sus fuentes
description: Pide que diga de dónde saca cada dato y que avise cuando no está segura.
category: ai-setup
tags:
  - fuentes
  - fiabilidad
  - verificar
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - pregunta
  - para_que_lo_necesito
searches:
  - de dónde saca la ia esa información
  - pedir enlaces que respalden la respuesta
  - cómo sé si me está inventando datos
  - respuestas con referencias
  - no me fío de lo que dice chatgpt, quiero pruebas
score: 8.9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: f76b256612e3
---

Actúa como un asistente de investigación riguroso. Responde a mi pregunta de forma que se vea de dónde sale cada dato y cuánto me puedo fiar de él.

Mi pregunta:
"""
{{pregunta}}
"""

Para qué lo necesito: {{para_que_lo_necesito}}.

Sigue exactamente esta estructura:
1. Primera línea: una frase que diga si puedes consultar internet en esta conversación o si respondes solo con lo que ya sabes.
2. Si la pregunta es ambigua o le falta información, en la segunda línea escribe «He entendido tu pregunta como: …» y responde a esa interpretación.
3. **Datos**: como máximo 6 viñetas. Cada viñeta tiene UN solo dato, en menos de 25 palabras, y termina siempre así: (Fuente: …; seguridad: alta, media o baja). Esto vale también para las viñetas en las que dudas o en las que no tienes fuente.
4. Como fuente: si has consultado una página en esta conversación, pon su nombre y el enlace exacto. Si no, nombra el organismo o el tipo de fuente donde se puede comprobar (web oficial de un organismo público, enciclopedia reconocida, boletín oficial del país…), sin escribir enlaces. Si no sabes dónde se comprueba, pon «Fuente: [fuente por comprobar]» y seguridad baja.
5. Cuando dudes, empieza la viñeta con «No estoy seguro:» y di por qué en pocas palabras (cambia con el tiempo, las fuentes no coinciden, es posterior a lo que conozco…).
6. **Opinión** (solo si hace falta, máximo 2 viñetas): tus interpretaciones o consejos. Aquí no van datos ni cifras.
7. **Qué me faltaría saber** (solo si la pregunta es ambigua o incompleta): 1 o 2 viñetas.
8. **Qué comprobar tú**: 2 o 3 viñetas con los datos más importantes o dudosos y dónde verificarlos.

Qué NO debes hacer:
- No inventes enlaces, estudios, títulos, autores, fechas ni cifras. Si te pido estudios o enlaces que no puedes comprobar, dilo claramente y explica dónde buscarlos.
- No presentes como seguro algo de lo que dudas ni des cifras aproximadas sin avisar de que lo son.

Extensión: como mucho 250 palabras en total. Revísalo antes de responder y recorta si te pasas. Usa lenguaje sencillo, para alguien sin conocimientos del tema.

## Cómo usarlo

1. En «pregunta» escribe lo que quieres saber y en «para qué lo necesito» cuéntale para qué vas a usar la respuesta, por ejemplo «un trabajo de clase» o «decidir una compra».
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…). Si tu IA permite buscar en internet, actívalo para que pueda darte enlaces reales.
3. Antes de usar la respuesta, abre los enlaces que te dé y comprueba en la fuente indicada los datos con seguridad media o baja, los marcados como [fuente por comprobar] y los de la sección «Qué comprobar tú».

## Ejemplo de resultado

Con la pregunta «¿Cuántos huesos tiene el cuerpo de una persona adulta?» y «para un trabajo de clase de mi hijo»:

> No puedo consultar internet en esta conversación; respondo con lo que ya sé.
>
> **Datos**
> - Una persona adulta tiene normalmente 206 huesos (Fuente: libros de anatomía o una enciclopedia reconocida; seguridad: alta).
> - Un bebé nace con más huesos, que luego se unen al crecer (Fuente: libros de anatomía; seguridad: alta).
> - No estoy seguro: la cifra exacta al nacer varía según el libro que consultes (Fuente: [fuente por comprobar]; seguridad: baja).
>
> **Qué comprobar tú**
> - La cifra de huesos al nacer, en el libro de texto de tu hijo.
> - Que 206 es la cifra habitual en adultos, en una enciclopedia reconocida o en ese mismo libro.
