window.POWER_PLANT_MODE = "population";
window.POWER_PLANT_WASM = "../m3-creature/pkg/residual_city.wasm?v=35";
window.powerPlantOnState = state => {
  const alive = state.seeds.filter(seed => seed.phase !== "dead");
  const set = (id, value) => { document.getElementById(id).textContent = value; };
  set("colony-count", state.population);
  set("birth-count", state.births);
  set("death-count", state.deaths);
  set("generation-count", Math.max(1, ...alive.map(seed => seed.generation + 1)));
  set("sail-average", alive.length ? `${Math.round(alive.reduce((sum, seed) => sum + seed.geneSail, 0) / alive.length * 100)}%` : "—");
};
