---
type: prompt
title: Planificar un viaje día a día
description: Organiza un itinerario con qué ver cada día, cómo moverse y un presupuesto aproximado, según tus gustos y el ritmo que quieras llevar.
category: daily-life
tags:
  - viajes
  - itinerario
  - vacaciones
  - presupuesto
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - destino
  - dias_y_fechas
  - viajeros_y_gustos
  - ritmo_y_presupuesto
searches:
  - qué ver en Roma en tres días
  - organizar las vacaciones con niños
  - ruta en coche por la costa una semana
  - viaje barato de fin de semana con mi pareja
  - me voy de paseo a otra ciudad y no sé qué conocer
score: 8.6
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: e68c17e11ce8
---

Actúa como una persona experta en organizar viajes. Prepárame un itinerario día a día con estos datos:

Destino o zona: {{destino}}
Días y fechas: {{dias_y_fechas}}
Quiénes viajamos y qué nos gusta: {{viajeros_y_gustos}}
Ritmo y presupuesto: {{ritmo_y_presupuesto}}

Cómo tienes que hacerlo:
1. Empieza con un resumen de 2 o 3 líneas de lo que has entendido del viaje.
2. Si el destino es vago (por ejemplo, «algún sitio de playa»), propón 2 o 3 opciones en una línea cada una y desarrolla el plan solo para la que mejor encaje, diciendo por qué.
3. Organiza cada día en mañana, tarde y noche. Agrupa los sitios por zonas para no ir y volver, y respeta el ritmo pedido: si es tranquilo, pocas visitas y tiempo libre; si es intenso, puedes llenar más el día.
4. Para cada día, explica cómo moverse: a pie, transporte público, taxi o vehículo propio, con un tiempo aproximado de desplazamiento.
5. Añade una tabla de presupuesto aproximado por persona o por grupo, con estas partidas: alojamiento, transporte, comida, entradas y extras. Da rangos (de tanto a tanto) en la moneda que yo indique o, si no la indico, en la del destino, y compáralo con mi presupuesto si te lo he dado.
6. Termina con 3 consejos prácticos (qué reservar antes, un plan alternativo si llueve, algo a tener en cuenta con quienes viajan).

Lo que NO debes hacer:
- No inventes precios exactos, horarios, días de cierre ni nombres de hoteles o restaurantes concretos. Recomienda tipos de alojamiento o zonas, y avisa de que los precios son estimaciones que hay que comprobar en las webs oficiales.
- No metas actividades que no encajen con nuestros gustos o con quienes viajan.
- Si falta un dato importante (desde dónde salimos, presupuesto, fechas), haz una suposición razonable, márcala [entre corchetes] y, al final, hazme como mucho 3 preguntas para afinar el plan.

Formato: un apartado por día con su título, listas cortas y la tabla de presupuesto. Como mucho unas 700 palabras; si el viaje dura más de 7 días, resume los días más tranquilos.

## Cómo usarlo

1. Rellena el destino, los días o fechas, quiénes viajan y qué les gusta, y el ritmo que quieres llevar con un presupuesto aproximado (si no lo sabes, escribe «sin decidir»).
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y responde a las preguntas que te haga al final para ajustar el plan.
3. Antes de reservar nada, comprueba en las webs oficiales los horarios, precios y días de cierre, y completa lo que haya quedado entre corchetes.

## Ejemplo de resultado

Con el destino «Roma», «3 días en abril», «pareja, nos gusta el arte y comer bien» y «ritmo tranquilo, presupuesto medio»:

> **Resumen:** tres días en Roma para una pareja, con arte, buena comida y tiempo para pasear sin prisas. Supongo que la llegada es la mañana del primer día [confirma la hora de llegada].
>
> **Día 1 – Centro histórico**
> - Mañana: Panteón y plaza Navona, todo a pie (unos 10 minutos entre ambos).
> - Tarde: paseo hasta la Fontana di Trevi y descanso en una terraza del barrio.
> - Noche: cena en el Trastevere; se llega andando en unos 25 minutos o en taxi.
>
> | Partida | Aproximado por persona (3 días) |
> |---|---|
> | Alojamiento | de 150 a 300 € |
> | Comida | de 90 a 160 € |
>
> *Son estimaciones: comprueba los precios actuales antes de reservar.*
