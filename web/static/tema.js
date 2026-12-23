// Runs before the first paint so the page never flashes in the wrong theme.
(function () {
  var gelap = matchMedia('(prefers-color-scheme: dark)');
  function pasang() {
    document.documentElement.classList.toggle('dark', gelap.matches);
  }
  pasang();
  gelap.addEventListener('change', pasang);
})();
