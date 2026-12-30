const address = document.getElementById("address");
const search = document.getElementById("search");

function normalizeAddress(value) {
    const text = value.trim();

    if (!text) {
        return "https://www.google.com";
    }

    if (/^https?:\/\//i.test(text)) {
        return text;
    }

    if (/^[\w.-]+\.[a-z]{2,}/i.test(text)) {
        return "https://" + text;
    }

    return "https://www.google.com/search?q=" +
        encodeURIComponent(text);
}

function navigate(value) {
    const url = normalizeAddress(value);

    address.value = url;

    window.location.href = url;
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
        history.back();
    });

document
    .getElementById("forward")
    .addEventListener("click", function() {
        history.forward();
    });

document
    .getElementById("reload")
    .addEventListener("click", function() {
        location.reload();
    });

document
    .getElementById("home")
    .addEventListener("click", function() {
        location.href = "https://www.google.com";
    });

document
    .querySelectorAll("[data-url]")
    .forEach(function(button) {
        button.addEventListener("click", function() {
            navigate(button.dataset.url);
        });
    });

document
    .getElementById("gemini")
    .addEventListener("click", function() {
        alert("Gemini появится в следующем обновлении STELARIUM.");
    });
