// Terminal of Tinsel's only script. The pages work without it: it adds a
// copy button to each block of terminal text, in December opens tonight's
// door on the advent calendar, and starts the recording once the page has
// loaded.

(function () {
  "use strict";

  function copyButtons() {
    if (!navigator.clipboard) {
      return;
    }
    document.querySelectorAll(".code").forEach(function (block) {
      var button = block.querySelector(".copy");
      var text = block.querySelector("code");
      if (!button || !text) {
        return;
      }
      button.hidden = false;
      button.addEventListener("click", function () {
        var say = function (word) {
          button.textContent = word;
          setTimeout(function () {
            button.textContent = "Copy";
          }, 2500);
        };
        navigator.clipboard.writeText(text.textContent).then(
          function () {
            say("Copied");
          },
          function () {
            // The browser refused: select the text so it can be copied by hand.
            var range = document.createRange();
            range.selectNodeContents(text);
            var selection = window.getSelection();
            selection.removeAllRanges();
            selection.addRange(range);
            say("Selected: press Ctrl or Cmd + C");
          }
        );
      });
    });
  }

  function tonightsDoor() {
    var now = new Date();
    if (now.getMonth() !== 11 || now.getDate() > 24) {
      return;
    }
    var door = document.querySelector('.door[data-night="' + now.getDate() + '"]');
    if (door) {
      door.open = true;
      door.classList.add("tonight");
    }
  }

  // The recording starts once the page has finished loading, so its download
  // never holds up the first paint. Until then, and for anyone who has asked
  // for less motion, it is a still with controls to start it.
  function playRecording() {
    if (window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      return;
    }
    document.querySelectorAll(".tv video").forEach(function (video) {
      var start = function () {
        video.controls = false;
        var playing = video.play();
        if (playing && playing.catch) {
          playing.catch(function () {
            // The browser won't play it unasked: leave the controls.
            video.controls = true;
          });
        }
      };
      // A moment after the load, not at it: on a quick connection the still
      // has not been painted yet when the load event fires.
      var soon = function () {
        setTimeout(start, 1500);
      };
      if (document.readyState === "complete") {
        soon();
      } else {
        window.addEventListener("load", soon);
      }
    });
  }

  copyButtons();
  tonightsDoor();
  playRecording();
})();
