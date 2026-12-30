
const address = document.getElementById("address");
const search = document.getElementById("search");
const welcome = document.getElementById("welcome");

function sendCommand(command) {
    if (window.ipc && window.ipc.postMessage) {
        window.ipc.postMessage(JSON.stringify(command));
    } else {
        console.error("STELARIUM IPC is unavailable");
    }
}

function normalizeAddress(value) {
    const text = value.trim();

    if (!text) {
        return "https://www.google.com";
    }

    if (/^https?:\/\//i.test(text)) {
        return text;
    }

    if (/^[\w.-]+\.[a-z]{2,}([/:?#].*)?$/i.test(text)) {
        return "https://" + text;
    }

    return "https://www.google.com/search?q=" +
        encodeURIComponent(text);
}

function navigate(value) {
    const url = normalizeAddress(value);

    address.value = url;
    welcome.hidden = true;

    sendCommand({
        cmd: "navigate",
        url: url
    });
}

document
    .getElementById("address-form")
    .addEventListener("submit", function(event) {
        event.preventDefault();
        navigate(address.value);
    });

document
    .getElementById("search-form")
    .addEventListener("submit", function(event) {
        event.preventDefault();
        navigate(search.value);
    });

document
    .getElementById("back")
    .addEventListener("click", function() {
        sendCommand({ cmd: "back" });
    });

document
    .getElementById("forward")
    .addEventListener("click", function() {
        sendCommand({ cmd: "forward" });
    });

document
    .getElementById("reload")
    .addEventListener("click", function() {
        sendCommand({ cmd: "reload" });
    });

document
    .getElementById("home")
    .addEventListener("click", function() {
        sendCommand({ cmd: "home" });

        welcome.hidden = false;
        address.value = "";
        search.value = "";
    });

document
    .querySelectorAll("[data-url]")
    .forEach(function(button) {
        button.addEventListener("click", function() {
            navigate(button.dataset.url);
        });
    });

document
    .getElementById("add-tab")
    .addEventListener("click", function() {
        sendCommand({ cmd: "home" });

        welcome.hidden = false;
        address.value = "";
        search.value = "";
    });

document
    .getElementById("gemini")
    .addEventListener("click", function() {
        alert("Gemini будет добавлен отдельным модулем.");
    });
