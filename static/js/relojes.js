function actualizarRelojes() {
  const ahora = new Date();
  document.querySelectorAll(".reloj").forEach((reloj) => {
    const timeZone = reloj.dataset.zona;
    reloj.querySelector("strong").textContent =
      ahora.toLocaleTimeString("es-ES", { timeZone, hourCycle: "h23" });
    reloj.querySelector("span").textContent =
      ahora.toLocaleDateString("es-ES", { timeZone, weekday: "long", day: "numeric", month: "short" });
  });
}
actualizarRelojes();
setInterval(actualizarRelojes, 1000);