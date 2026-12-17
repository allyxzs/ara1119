//! Trilingual stepping-stone page (EN default, PT, ES).
//! Every UI string comes from the embedded i18n JSON; all three
//! languages share the exact same key set (enforced by tests).
//! Preference is saved in localStorage; English is the default.

pub const DICTS_JSON: &str = r#"{"en":{"title":"Mental Health Plan","subtitle":"A path of stepping stones: small weekly steps for sleep, movement, calm, people or routine — gradual by design, only on this machine.","badge":"Stepping-stone path · local only","crisis":"If you are in crisis or thinking about harming yourself, please seek professional help or your local emergency services right now. This plan is a gentle routine builder, not therapy, diagnosis or treatment, and it cannot help in an emergency.","demoTitle":"The demo path: 6 weeks of calm","demoHint":"Each stone is one week; the number is minutes per session. Steps grow about 10% a week — never a jump.","loadDemo":"Reload demo plan","listTitle":"Week by week","formTitle":"Build your own path","formHint":"Pick a focus and a pace you could keep on a bad week, not your best week. Nothing is saved or sent anywhere.","fFocus":"Focus","fWeeks":"Weeks (2–12)","fMinutes":"Minutes per session (5–60)","fDays":"Days per week (1–7)","fStart":"Starting level (1–5)","submit":"Build plan","result":"Plan built","error":"Could not build the plan. Check the values and try again.","weeks":"Weeks","totalMinutes":"Total minutes","sessions":"Sessions","finalMinutes":"Final step (min)","week":"Week","minPer":"min/session","restDays":"rest days","checkpoint":"review checkpoint","milestone_halfway":"halfway milestone","milestone_final":"final milestone","focus_sleep":"Sleep","focus_movement":"Movement","focus_calm":"Calm","focus_social":"People","focus_routine":"Routine","act_sleep_wind_down":"Wind down without screens","act_sleep_same_time":"Same bedtime as yesterday","act_sleep_dim":"Dim the lights early","act_sleep_morning_light":"Morning daylight","act_movement_walk":"Walk around the block","act_movement_stretch":"Gentle stretching","act_movement_stairs":"Take the stairs once","act_movement_dance":"One song, move freely","act_calm_breathing":"Slow breathing 4-4-6","act_calm_grounding":"Grounding 5-4-3-2-1","act_calm_pause":"A pause with tea or water","act_calm_nature":"Look at something alive","act_social_message":"Message someone kind","act_social_call":"A short call","act_social_meet":"Meet for a walk or coffee","act_social_group":"One group activity","act_routine_anchor":"One anchor at the same time","act_routine_list":"Tomorrow's tiny list","act_routine_tidy":"Tidy one small corner","act_routine_review":"Review the week kindly","note_gentle":"Missing a day is data, not failure — just take the next stone.","note_rest":"Rest days are part of the plan, not a break from it.","note_review":"At each checkpoint, shrink the step if life got heavier.","note_professional":"A health professional can tailor support in ways a plan cannot.","limits":"Honest limits: this is a gradual routine builder with simple growth rules — not therapy, diagnosis, treatment or a prescription. It does not know your health, medication or history. If symptoms persist or worsen, please talk to a qualified health professional. The demo plan is fictional (reference date 2026-12-17).","footer":"ARA 1119 · runs only on 127.0.0.1:11190 · no account, no telemetry, no external network."},"pt":{"title":"Plano de Saúde Mental","subtitle":"Um caminho de pedras: passos semanais pequenos para sono, movimento, calma, pessoas ou rotina — gradual por desenho, só nesta máquina.","badge":"Caminho de pedras · só local","crisis":"Se você está em crise ou pensando em se machucar, procure ajuda profissional ou o serviço de emergência local agora mesmo. Este plano é um montador gentil de rotina, não terapia, diagnóstico nem tratamento, e não pode ajudar numa emergência.","demoTitle":"O caminho da demo: 6 semanas de calma","demoHint":"Cada pedra é uma semana; o número é minutos por sessão. Os passos crescem cerca de 10% por semana — nunca um salto.","loadDemo":"Recarregar plano da demo","listTitle":"Semana a semana","formTitle":"Monte seu próprio caminho","formHint":"Escolha um foco e um ritmo que você manteria numa semana ruim, não na melhor. Nada é salvo nem enviado.","fFocus":"Foco","fWeeks":"Semanas (2–12)","fMinutes":"Minutos por sessão (5–60)","fDays":"Dias por semana (1–7)","fStart":"Nível inicial (1–5)","submit":"Montar plano","result":"Plano montado","error":"Não foi possível montar o plano. Confira os valores e tente de novo.","weeks":"Semanas","totalMinutes":"Minutos no total","sessions":"Sessões","finalMinutes":"Passo final (min)","week":"Semana","minPer":"min/sessão","restDays":"dias de descanso","checkpoint":"ponto de revisão","milestone_halfway":"marco da metade","milestone_final":"marco final","focus_sleep":"Sono","focus_movement":"Movimento","focus_calm":"Calma","focus_social":"Pessoas","focus_routine":"Rotina","act_sleep_wind_down":"Desacelerar sem telas","act_sleep_same_time":"Mesmo horário de ontem","act_sleep_dim":"Luz baixa cedo","act_sleep_morning_light":"Luz do dia pela manhã","act_movement_walk":"Caminhar no quarteirão","act_movement_stretch":"Alongamento gentil","act_movement_stairs":"Subir escadas uma vez","act_movement_dance":"Uma música, mover livre","act_calm_breathing":"Respiração lenta 4-4-6","act_calm_grounding":"Aterramento 5-4-3-2-1","act_calm_pause":"Pausa com chá ou água","act_calm_nature":"Olhar algo vivo","act_social_message":"Mensagem para alguém gentil","act_social_call":"Uma ligação curta","act_social_meet":"Encontrar para caminhar ou café","act_social_group":"Uma atividade em grupo","act_routine_anchor":"Uma âncora no mesmo horário","act_routine_list":"Listinha de amanhã","act_routine_tidy":"Arrumar um cantinho","act_routine_review":"Revisar a semana com gentileza","note_gentle":"Perder um dia é dado, não fracasso — só pegue a próxima pedra.","note_rest":"Dias de descanso fazem parte do plano, não são uma pausa dele.","note_review":"Em cada revisão, diminua o passo se a vida pesou.","note_professional":"Um profissional de saúde pode ajustar o apoio de formas que um plano não pode.","limits":"Limites honestos: é um montador gradual de rotina com regras simples de crescimento — não é terapia, diagnóstico, tratamento nem prescrição. Ele não conhece sua saúde, medicação ou histórico. Se os sintomas persistirem ou piorarem, fale com um profissional de saúde qualificado. O plano da demo é fictício (data de referência 2026-12-17).","footer":"ARA 1119 · roda só em 127.0.0.1:11190 · sem conta, sem telemetria, sem rede externa."},"es":{"title":"Plan de Salud Mental","subtitle":"Un camino de piedras: pasos semanales pequeños para sueño, movimiento, calma, personas o rutina: gradual por diseño, solo en esta máquina.","badge":"Camino de piedras · solo local","crisis":"Si estás en crisis o pensando en hacerte daño, busca ayuda profesional o los servicios de emergencia locales ahora mismo. Este plan es un constructor amable de rutina, no terapia, diagnóstico ni tratamiento, y no puede ayudar en una emergencia.","demoTitle":"El camino de la demo: 6 semanas de calma","demoHint":"Cada piedra es una semana; el número es minutos por sesión. Los pasos crecen cerca de 10% por semana: nunca un salto.","loadDemo":"Recargar plan de la demo","listTitle":"Semana a semana","formTitle":"Construye tu propio camino","formHint":"Elige un foco y un ritmo que mantendrías en una semana mala, no en la mejor. Nada se guarda ni se envía.","fFocus":"Foco","fWeeks":"Semanas (2–12)","fMinutes":"Minutos por sesión (5–60)","fDays":"Días por semana (1–7)","fStart":"Nivel inicial (1–5)","submit":"Construir plan","result":"Plan construido","error":"No se pudo construir el plan. Revisa los valores e inténtalo de nuevo.","weeks":"Semanas","totalMinutes":"Minutos en total","sessions":"Sesiones","finalMinutes":"Paso final (min)","week":"Semana","minPer":"min/sesión","restDays":"días de descanso","checkpoint":"punto de revisión","milestone_halfway":"hito de mitad","milestone_final":"hito final","focus_sleep":"Sueño","focus_movement":"Movimiento","focus_calm":"Calma","focus_social":"Personas","focus_routine":"Rutina","act_sleep_wind_down":"Desacelerar sin pantallas","act_sleep_same_time":"Misma hora que ayer","act_sleep_dim":"Luz baja temprano","act_sleep_morning_light":"Luz del día por la mañana","act_movement_walk":"Caminar por la manzana","act_movement_stretch":"Estiramiento suave","act_movement_stairs":"Subir escaleras una vez","act_movement_dance":"Una canción, moverse libre","act_calm_breathing":"Respiración lenta 4-4-6","act_calm_grounding":"Anclaje 5-4-3-2-1","act_calm_pause":"Pausa con té o agua","act_calm_nature":"Mirar algo vivo","act_social_message":"Mensaje a alguien amable","act_social_call":"Una llamada corta","act_social_meet":"Encontrarse a caminar o un café","act_social_group":"Una actividad en grupo","act_routine_anchor":"Un ancla a la misma hora","act_routine_list":"Listita de mañana","act_routine_tidy":"Ordenar un rincón","act_routine_review":"Revisar la semana con amabilidad","note_gentle":"Perder un día es un dato, no un fracaso: solo toma la siguiente piedra.","note_rest":"Los días de descanso son parte del plan, no una pausa de él.","note_review":"En cada revisión, reduce el paso si la vida se hizo más pesada.","note_professional":"Un profesional de salud puede ajustar el apoyo de formas que un plan no puede.","limits":"Límites honestos: es un constructor gradual de rutina con reglas simples de crecimiento: no es terapia, diagnóstico, tratamiento ni prescripción. No conoce tu salud, medicación ni historia. Si los síntomas persisten o empeoran, habla con un profesional de salud calificado. El plan de la demo es ficticio (fecha de referencia 2026-12-17).","footer":"ARA 1119 · funciona solo en 127.0.0.1:11190 · sin cuenta, sin telemetría, sin red externa."}}"#;

pub const PAGE: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Mental Health Plan · ARA 1119</title>
<style>
:root{--bg:#121a0c;--accent:#a3e635;--accent2:#facc15;--text:#f4fbe8;--muted:#b5c49a;--border:rgba(163,230,53,.28);--glow1:rgba(101,163,13,.35);--glow2:rgba(234,179,8,.22)}

*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;background:radial-gradient(900px 500px at 15% -10%,var(--glow1),transparent 60%),radial-gradient(800px 500px at 95% 0%,var(--glow2),transparent 55%),var(--bg);color:var(--text);min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:28px 18px 48px}
header{display:flex;flex-wrap:wrap;gap:18px;align-items:flex-start;justify-content:space-between}
.brand{display:flex;gap:16px;align-items:center;min-width:260px;flex:1}
.mark{width:64px;height:64px;border-radius:20px;background:linear-gradient(140deg,var(--accent),var(--accent2));display:flex;align-items:center;justify-content:center;font-weight:800;font-size:1.05rem;color:#0b0f14;box-shadow:0 12px 32px var(--glow1);flex:none}
h1{margin:0;font-size:clamp(1.7rem,4vw,2.6rem);letter-spacing:-.02em}
.sub{color:var(--muted);margin:6px 0 0;max-width:640px;line-height:1.5}
.pill{display:inline-block;margin-top:10px;padding:5px 12px;border:1px solid var(--border);border-radius:999px;color:var(--accent);font-size:.82rem;background:rgba(255,255,255,.04)}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.05);border:1px solid var(--border);border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:var(--muted);padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.active{background:linear-gradient(120deg,var(--accent),var(--accent2));color:#0b0f14}
.crisis{margin:22px 0 0;padding:16px 20px;border-radius:18px;border:1px solid rgba(251,113,133,.55);background:linear-gradient(120deg,rgba(251,113,133,.16),rgba(251,113,133,.05));line-height:1.55;font-weight:600}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(340px,100%),1fr));gap:18px;margin-top:20px}
.card{background:linear-gradient(160deg,rgba(255,255,255,.07),rgba(255,255,255,.02));border:1px solid var(--border);border-radius:24px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 18px 40px rgba(0,0,0,.35)}
.card.wide{grid-column:1/-1}
.card h2{margin:0 0 6px;font-size:1.15rem}
.hint{color:var(--muted);line-height:1.5;margin:0 0 14px}
.stats{display:flex;flex-wrap:wrap;gap:12px;margin-top:16px}
.stat{flex:1 1 120px;background:rgba(0,0,0,.25);border:1px solid var(--border);border-radius:16px;padding:12px 14px}
.stat b{display:block;font-size:1.9rem;line-height:1.1;background:linear-gradient(120deg,var(--accent),var(--accent2));-webkit-background-clip:text;background-clip:text;color:transparent}
.stat span{color:var(--muted);font-size:.85rem}
button.action{margin-top:16px;border:0;cursor:pointer;padding:12px 22px;border-radius:999px;font-weight:800;color:#0b0f14;background:linear-gradient(120deg,var(--accent),var(--accent2))}
button.ghost{background:transparent;color:var(--accent);border:1px solid var(--border)}
.row{display:flex;flex-wrap:wrap;gap:10px;align-items:center;justify-content:space-between;padding:10px 0;border-bottom:1px dashed var(--border)}
.row:last-child{border-bottom:0}
.chip{display:inline-block;padding:3px 10px;border-radius:999px;border:1px solid var(--border);font-size:.8rem;color:var(--muted);margin:2px}
.meter{height:8px;border-radius:99px;background:rgba(255,255,255,.09);overflow:hidden;flex:1 1 120px}
.meter i{display:block;height:100%;background:linear-gradient(90deg,var(--accent),var(--accent2))}
label{display:block;color:var(--muted);font-size:.88rem;margin:12px 0 5px}
input,select{width:100%;padding:11px 13px;border-radius:12px;border:1px solid var(--border);background:rgba(0,0,0,.3);color:var(--text);font-size:1rem}
.fields{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(150px,100%),1fr));gap:6px 14px}
#result{margin-top:16px;line-height:1.6;white-space:pre-wrap}
.limits{margin-top:20px;color:var(--muted);line-height:1.6;border:1px solid var(--border);border-radius:18px;padding:16px 20px;background:rgba(255,255,255,.03)}
footer{color:var(--muted);margin-top:18px;font-size:.88rem}


.stones{display:flex;align-items:flex-end;gap:10px;min-height:200px;flex-wrap:wrap}
.stone{flex:1 1 90px;text-align:center;padding:16px 8px;border-radius:46% 54% 52% 48%/58% 60% 40% 42%;background:linear-gradient(150deg,var(--accent),#4d7c0f);color:#16240a;font-weight:800;box-shadow:0 12px 24px rgba(0,0,0,.35)}
.stone:last-child{background:linear-gradient(150deg,var(--accent2),var(--accent))}
.stone b{display:block;font-size:1.7rem}.stone span{font-size:.78rem;font-weight:700}

</style>
</head>
<body>
<div class="wrap">
<header>
  <div class="brand"><div class="mark">1119</div>
    <div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
    <span class="pill" data-i18n="badge"></span></div>
  </div>
  <nav class="langs" aria-label="Language">
    <button type="button" data-lang="en">EN</button>
    <button type="button" data-lang="pt">PT</button>
    <button type="button" data-lang="es">ES</button>
  </nav>
</header>
<div class="crisis" data-i18n="crisis"></div>
<main class="grid">
  <section class="card wide"><h2 data-i18n="demoTitle"></h2><p class="hint" data-i18n="demoHint"></p>
    <div id="hero"></div><div class="stats" id="stats"></div>
    <button type="button" class="action ghost" id="loadDemo" data-i18n="loadDemo"></button>
    <p class="hint" id="status"></p></section>
  <section class="card"><h2 data-i18n="listTitle"></h2><div id="list"></div></section>
  <section class="card"><h2 data-i18n="formTitle"></h2><p class="hint" data-i18n="formHint"></p>
    <div class="fields">
<div><label data-i18n="fFocus"></label><select id="f-focus">
<option value="calm" data-i18n="focus_calm"></option><option value="sleep" data-i18n="focus_sleep"></option>
<option value="movement" data-i18n="focus_movement"></option><option value="social" data-i18n="focus_social"></option>
<option value="routine" data-i18n="focus_routine"></option></select></div>
<div><label data-i18n="fWeeks"></label><input id="f-weeks" type="number" min="2" max="12" value="6"></div>
<div><label data-i18n="fMinutes"></label><input id="f-minutes" type="number" min="5" max="60" value="10"></div>
<div><label data-i18n="fDays"></label><input id="f-days" type="number" min="1" max="7" value="4"></div>
<div><label data-i18n="fStart"></label><input id="f-start" type="number" min="1" max="5" value="2"></div></div>
    <button type="button" class="action" id="submitBtn" data-i18n="submit"></button>
    <div id="result"></div></section>
</main>
<div class="limits" data-i18n="limits"></div>
<footer data-i18n="footer"></footer>
</div>
<script id="i18n-data" type="application/json">{"en":{"title":"Mental Health Plan","subtitle":"A path of stepping stones: small weekly steps for sleep, movement, calm, people or routine — gradual by design, only on this machine.","badge":"Stepping-stone path · local only","crisis":"If you are in crisis or thinking about harming yourself, please seek professional help or your local emergency services right now. This plan is a gentle routine builder, not therapy, diagnosis or treatment, and it cannot help in an emergency.","demoTitle":"The demo path: 6 weeks of calm","demoHint":"Each stone is one week; the number is minutes per session. Steps grow about 10% a week — never a jump.","loadDemo":"Reload demo plan","listTitle":"Week by week","formTitle":"Build your own path","formHint":"Pick a focus and a pace you could keep on a bad week, not your best week. Nothing is saved or sent anywhere.","fFocus":"Focus","fWeeks":"Weeks (2–12)","fMinutes":"Minutes per session (5–60)","fDays":"Days per week (1–7)","fStart":"Starting level (1–5)","submit":"Build plan","result":"Plan built","error":"Could not build the plan. Check the values and try again.","weeks":"Weeks","totalMinutes":"Total minutes","sessions":"Sessions","finalMinutes":"Final step (min)","week":"Week","minPer":"min/session","restDays":"rest days","checkpoint":"review checkpoint","milestone_halfway":"halfway milestone","milestone_final":"final milestone","focus_sleep":"Sleep","focus_movement":"Movement","focus_calm":"Calm","focus_social":"People","focus_routine":"Routine","act_sleep_wind_down":"Wind down without screens","act_sleep_same_time":"Same bedtime as yesterday","act_sleep_dim":"Dim the lights early","act_sleep_morning_light":"Morning daylight","act_movement_walk":"Walk around the block","act_movement_stretch":"Gentle stretching","act_movement_stairs":"Take the stairs once","act_movement_dance":"One song, move freely","act_calm_breathing":"Slow breathing 4-4-6","act_calm_grounding":"Grounding 5-4-3-2-1","act_calm_pause":"A pause with tea or water","act_calm_nature":"Look at something alive","act_social_message":"Message someone kind","act_social_call":"A short call","act_social_meet":"Meet for a walk or coffee","act_social_group":"One group activity","act_routine_anchor":"One anchor at the same time","act_routine_list":"Tomorrow's tiny list","act_routine_tidy":"Tidy one small corner","act_routine_review":"Review the week kindly","note_gentle":"Missing a day is data, not failure — just take the next stone.","note_rest":"Rest days are part of the plan, not a break from it.","note_review":"At each checkpoint, shrink the step if life got heavier.","note_professional":"A health professional can tailor support in ways a plan cannot.","limits":"Honest limits: this is a gradual routine builder with simple growth rules — not therapy, diagnosis, treatment or a prescription. It does not know your health, medication or history. If symptoms persist or worsen, please talk to a qualified health professional. The demo plan is fictional (reference date 2026-12-17).","footer":"ARA 1119 · runs only on 127.0.0.1:11190 · no account, no telemetry, no external network."},"pt":{"title":"Plano de Saúde Mental","subtitle":"Um caminho de pedras: passos semanais pequenos para sono, movimento, calma, pessoas ou rotina — gradual por desenho, só nesta máquina.","badge":"Caminho de pedras · só local","crisis":"Se você está em crise ou pensando em se machucar, procure ajuda profissional ou o serviço de emergência local agora mesmo. Este plano é um montador gentil de rotina, não terapia, diagnóstico nem tratamento, e não pode ajudar numa emergência.","demoTitle":"O caminho da demo: 6 semanas de calma","demoHint":"Cada pedra é uma semana; o número é minutos por sessão. Os passos crescem cerca de 10% por semana — nunca um salto.","loadDemo":"Recarregar plano da demo","listTitle":"Semana a semana","formTitle":"Monte seu próprio caminho","formHint":"Escolha um foco e um ritmo que você manteria numa semana ruim, não na melhor. Nada é salvo nem enviado.","fFocus":"Foco","fWeeks":"Semanas (2–12)","fMinutes":"Minutos por sessão (5–60)","fDays":"Dias por semana (1–7)","fStart":"Nível inicial (1–5)","submit":"Montar plano","result":"Plano montado","error":"Não foi possível montar o plano. Confira os valores e tente de novo.","weeks":"Semanas","totalMinutes":"Minutos no total","sessions":"Sessões","finalMinutes":"Passo final (min)","week":"Semana","minPer":"min/sessão","restDays":"dias de descanso","checkpoint":"ponto de revisão","milestone_halfway":"marco da metade","milestone_final":"marco final","focus_sleep":"Sono","focus_movement":"Movimento","focus_calm":"Calma","focus_social":"Pessoas","focus_routine":"Rotina","act_sleep_wind_down":"Desacelerar sem telas","act_sleep_same_time":"Mesmo horário de ontem","act_sleep_dim":"Luz baixa cedo","act_sleep_morning_light":"Luz do dia pela manhã","act_movement_walk":"Caminhar no quarteirão","act_movement_stretch":"Alongamento gentil","act_movement_stairs":"Subir escadas uma vez","act_movement_dance":"Uma música, mover livre","act_calm_breathing":"Respiração lenta 4-4-6","act_calm_grounding":"Aterramento 5-4-3-2-1","act_calm_pause":"Pausa com chá ou água","act_calm_nature":"Olhar algo vivo","act_social_message":"Mensagem para alguém gentil","act_social_call":"Uma ligação curta","act_social_meet":"Encontrar para caminhar ou café","act_social_group":"Uma atividade em grupo","act_routine_anchor":"Uma âncora no mesmo horário","act_routine_list":"Listinha de amanhã","act_routine_tidy":"Arrumar um cantinho","act_routine_review":"Revisar a semana com gentileza","note_gentle":"Perder um dia é dado, não fracasso — só pegue a próxima pedra.","note_rest":"Dias de descanso fazem parte do plano, não são uma pausa dele.","note_review":"Em cada revisão, diminua o passo se a vida pesou.","note_professional":"Um profissional de saúde pode ajustar o apoio de formas que um plano não pode.","limits":"Limites honestos: é um montador gradual de rotina com regras simples de crescimento — não é terapia, diagnóstico, tratamento nem prescrição. Ele não conhece sua saúde, medicação ou histórico. Se os sintomas persistirem ou piorarem, fale com um profissional de saúde qualificado. O plano da demo é fictício (data de referência 2026-12-17).","footer":"ARA 1119 · roda só em 127.0.0.1:11190 · sem conta, sem telemetria, sem rede externa."},"es":{"title":"Plan de Salud Mental","subtitle":"Un camino de piedras: pasos semanales pequeños para sueño, movimiento, calma, personas o rutina: gradual por diseño, solo en esta máquina.","badge":"Camino de piedras · solo local","crisis":"Si estás en crisis o pensando en hacerte daño, busca ayuda profesional o los servicios de emergencia locales ahora mismo. Este plan es un constructor amable de rutina, no terapia, diagnóstico ni tratamiento, y no puede ayudar en una emergencia.","demoTitle":"El camino de la demo: 6 semanas de calma","demoHint":"Cada piedra es una semana; el número es minutos por sesión. Los pasos crecen cerca de 10% por semana: nunca un salto.","loadDemo":"Recargar plan de la demo","listTitle":"Semana a semana","formTitle":"Construye tu propio camino","formHint":"Elige un foco y un ritmo que mantendrías en una semana mala, no en la mejor. Nada se guarda ni se envía.","fFocus":"Foco","fWeeks":"Semanas (2–12)","fMinutes":"Minutos por sesión (5–60)","fDays":"Días por semana (1–7)","fStart":"Nivel inicial (1–5)","submit":"Construir plan","result":"Plan construido","error":"No se pudo construir el plan. Revisa los valores e inténtalo de nuevo.","weeks":"Semanas","totalMinutes":"Minutos en total","sessions":"Sesiones","finalMinutes":"Paso final (min)","week":"Semana","minPer":"min/sesión","restDays":"días de descanso","checkpoint":"punto de revisión","milestone_halfway":"hito de mitad","milestone_final":"hito final","focus_sleep":"Sueño","focus_movement":"Movimiento","focus_calm":"Calma","focus_social":"Personas","focus_routine":"Rutina","act_sleep_wind_down":"Desacelerar sin pantallas","act_sleep_same_time":"Misma hora que ayer","act_sleep_dim":"Luz baja temprano","act_sleep_morning_light":"Luz del día por la mañana","act_movement_walk":"Caminar por la manzana","act_movement_stretch":"Estiramiento suave","act_movement_stairs":"Subir escaleras una vez","act_movement_dance":"Una canción, moverse libre","act_calm_breathing":"Respiración lenta 4-4-6","act_calm_grounding":"Anclaje 5-4-3-2-1","act_calm_pause":"Pausa con té o agua","act_calm_nature":"Mirar algo vivo","act_social_message":"Mensaje a alguien amable","act_social_call":"Una llamada corta","act_social_meet":"Encontrarse a caminar o un café","act_social_group":"Una actividad en grupo","act_routine_anchor":"Un ancla a la misma hora","act_routine_list":"Listita de mañana","act_routine_tidy":"Ordenar un rincón","act_routine_review":"Revisar la semana con amabilidad","note_gentle":"Perder un día es un dato, no un fracaso: solo toma la siguiente piedra.","note_rest":"Los días de descanso son parte del plan, no una pausa de él.","note_review":"En cada revisión, reduce el paso si la vida se hizo más pesada.","note_professional":"Un profesional de salud puede ajustar el apoyo de formas que un plan no puede.","limits":"Límites honestos: es un constructor gradual de rutina con reglas simples de crecimiento: no es terapia, diagnóstico, tratamiento ni prescripción. No conoce tu salud, medicación ni historia. Si los síntomas persisten o empeoran, habla con un profesional de salud calificado. El plan de la demo es ficticio (fecha de referencia 2026-12-17).","footer":"ARA 1119 · funciona solo en 127.0.0.1:11190 · sin cuenta, sin telemetría, sin red externa."}}</script>
<script>
const I18N = JSON.parse(document.getElementById("i18n-data").textContent);
let lang = localStorage.getItem("ara1119-lang") || "en";
if (!I18N[lang]) lang = "en";
let demoData = null, lastResult = null;
function t(k) { return I18N[lang][k] || k; }
function fmt(n) { return (Math.round(n * 100) / 100).toString(); }
function stat(v, label) { return '<div class="stat"><b>' + v + '</b><span>' + label + '</span></div>'; }
function applyLang() {
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.title = t("title") + " · ARA 1119";
  document.querySelectorAll("[data-i18n]").forEach(e => e.textContent = t(e.dataset.i18n));
  document.querySelectorAll("[data-lang]").forEach(b => b.classList.toggle("active", b.dataset.lang === lang));
  if (demoData) renderDemo(demoData);
  if (lastResult) renderResult(lastResult);
  if (typeof onLang === "function") onLang();
}
document.querySelectorAll("[data-lang]").forEach(b => b.onclick = () => {
  lang = b.dataset.lang;
  localStorage.setItem("ara1119-lang", lang);
  applyLang();
});
async function loadDemo() {
  try { const r = await fetch("/api/demo"); demoData = await r.json(); renderDemo(demoData); }
  catch (e) { document.getElementById("status").textContent = t("error"); }
}
document.getElementById("loadDemo").onclick = loadDemo;
document.getElementById("submitBtn").onclick = async () => {
  try {
    const r = await fetch("/api/plan", { method: "POST", headers: {"content-type": "application/json"}, body: JSON.stringify(buildPayload()) });
    const d = await r.json();
    if (!r.ok) throw new Error(d.error || "error");
    lastResult = d; renderResult(d);
  } catch (e) { document.getElementById("result").textContent = t("error") + " " + e.message; }
};

function renderDemo(d) {
  document.getElementById("hero").innerHTML = '<div class="stones">' + d.weeks.map((w, i) =>
    '<div class="stone" style="margin-bottom:' + (i * 22) + 'px"><b>' + w.minutesPerDay + '</b><span>' +
    t("week") + " " + w.week + "</span></div>").join("") + "</div>";
  document.getElementById("stats").innerHTML =
    stat(d.summary.weeks, t("weeks")) + stat(d.summary.totalMinutes, t("totalMinutes")) +
    stat(d.summary.totalSessions, t("sessions")) + stat(d.summary.finalMinutes, t("finalMinutes"));
  document.getElementById("list").innerHTML = d.weeks.map(w =>
    '<div class="row"><span><b>' + t("week") + " " + w.week + "</b> · " + t("act_" + w.action) + "</span>" +
    '<span class="chip">' + w.minutesPerDay + " " + t("minPer") + '</span>' +
    '<span class="chip">' + w.restDays + " " + t("restDays") + "</span>" +
    (w.checkpoint ? '<span class="chip">' + t("checkpoint") + "</span>" : "") +
    (w.milestone !== "none" ? '<span class="chip">' + t("milestone_" + w.milestone) + "</span>" : "") +
    "</div>").join("") +
    d.notes.map(n => '<span class="chip">' + t("note_" + n) + "</span>").join("");
}
function buildPayload() {
  return { focus: document.getElementById("f-focus").value,
    weeks: Number(document.getElementById("f-weeks").value),
    minutesPerDay: Number(document.getElementById("f-minutes").value),
    daysPerWeek: Number(document.getElementById("f-days").value),
    startLevel: Number(document.getElementById("f-start").value) };
}
function renderResult(d) {
  renderDemo(d);
  document.getElementById("result").textContent = t("result") + ": " + t("focus_" + d.input.focus) +
    " · " + d.summary.weeks + " " + t("weeks") + " · " + d.summary.totalMinutes + " " + t("totalMinutes");
}

applyLang(); loadDemo();
</script>
</body>
</html>
"#;
