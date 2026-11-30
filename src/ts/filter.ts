// Filtering scripts.

import { invoke } from "@tauri-apps/api/core";
import { fetchPlayers } from "./table";

export type FilterSettings = {
    birth_years: [number, number],
    national_team_check: boolean | null,
    second_nationality_check: boolean | null,
    declared_check: boolean | null,
    include_nationalities: number[],
    exclude_nationalities: number[],
    include_clubs_contracted: number[],
    exclude_clubs_contracted: number[],
    include_clubs_playing: number[],
    exclude_clubs_playing: number[],
    include_comps_contracted: number[],
    exclude_comps_contracted: number[],
    include_comps_playing: number[],
    exclude_comps_playing: number[],
    include_nations_contracted: number[],
    exclude_nations_contracted: number[],
    include_nations_playing: number[],
    exclude_nations_playing: number[],
}

type IncludeExclude = "Include" | "Exclude";

//let FILTER_CACHE = "";

// Load the filter settings from backend and update the filters.
const updateFilters = async (filterSettings: FilterSettings) => {
    updateBirthYearFilter(filterSettings);

    updateRadioButton("can-play-for-country", filterSettings.national_team_check);
    updateRadioButton("second-nationality", filterSettings.second_nationality_check);
    updateRadioButton("has-declared", filterSettings.declared_check);

    await addIncludeExcludeFields("Include", "Nationality", filterSettings.include_nationalities);
    await addIncludeExcludeFields("Exclude", "Nationality", filterSettings.exclude_nationalities);
    await addIncludeExcludeFields("Include", "Club Contracted", filterSettings.include_clubs_contracted);
    await addIncludeExcludeFields("Exclude", "Club Contracted", filterSettings.exclude_clubs_contracted);
    await addIncludeExcludeFields("Include", "Club Playing", filterSettings.include_clubs_playing);
    await addIncludeExcludeFields("Exclude", "Club Playing", filterSettings.exclude_clubs_playing);
    await addIncludeExcludeFields("Include", "Competition Contracted", filterSettings.include_comps_contracted);
    await addIncludeExcludeFields("Exclude", "Competition Contracted", filterSettings.exclude_comps_contracted);
    await addIncludeExcludeFields("Include", "Competition Playing", filterSettings.include_comps_playing);
    await addIncludeExcludeFields("Exclude", "Competition Playing", filterSettings.exclude_comps_playing);
    await addIncludeExcludeFields("Include", "Nation Contracted", filterSettings.include_nations_contracted);
    await addIncludeExcludeFields("Exclude", "Nation Contracted", filterSettings.exclude_nations_contracted);
    await addIncludeExcludeFields("Include", "Nation Playing", filterSettings.include_nations_playing);
    await addIncludeExcludeFields("Exclude", "Nation Playing", filterSettings.exclude_nations_playing);
};

// Create the filter elements.
export const createFilterLayer = async (main: HTMLElement, filtersButton: HTMLButtonElement) => {
    const filterEffect = document.createElement("div");
    filterEffect.id = "filter-canvas";
    filterEffect.style.display = "none";

    const filterMenu = document.createElement("div");
    filterMenu.id = "filter-menu";
    filterMenu.style.display = "none";

    const filterContainer = document.createElement("div");
    filterContainer.id = "filter-container";
    filterContainer.className = "filter-category";

    filtersButton.onclick = () => {
        filterEffect.style.display = "";
        filterMenu.style.display = "";

        // Remove the main scrollbar.
        document.body.style.overflow = "hidden";

        updateFilterColumns();
    };

    const filters = document.createElement("fieldset");
    filters.className = "filter-category";

    const legend = document.createElement("legend");
    legend.textContent = "Filters";
    filters.appendChild(legend);
    filterContainer.appendChild(filters);

    createBirthYearFilter(filters);
    createEitherYesNo(filters, "Can Play for Country", "can-play-for-country");
    createEitherYesNo(filters, "Has Second Nationality", "second-nationality");
    createEitherYesNo(filters, "Has Declared for Nation", "has-declared");

    createIncludeExcludeFieldset("Include", filterContainer);
    createIncludeExcludeFieldset("Exclude", filterContainer);

    // const cancelFiltersButton = document.createElement("button");
    // cancelFiltersButton.textContent = "Cancel";
    // cancelFiltersButton.onclick = () => {
    //     onCancelFiltersButtonClick(filterMenu, filterEffect, filterContainer);
    // }

    const applyFiltersButton = document.createElement("button");
    applyFiltersButton.textContent = "Apply";
    applyFiltersButton.onclick = () => {
        onApplyFiltersButtonClick(filterMenu, filterEffect, filterContainer);
    };

    // Bind filter-apply to the enter key.
    onkeyup = (e) => {
        if (filterMenu.style.display !== "none") {
            if (e.code === "Enter") {
                onApplyFiltersButtonClick(filterMenu, filterEffect, filterContainer);
            }
            // else if (e.code === "Escape") {
            //     onCancelFiltersButtonClick(filterMenu, filterEffect, filterContainer);
            // }
        }
    };

    filterMenu.append(filterContainer, applyFiltersButton);
    main.append(filterMenu, filterEffect);

    let filterSettings = await invoke("load_filter_settings") as FilterSettings;
    await updateFilters(filterSettings);
    //FILTER_CACHE = filterContainer.innerHTML;
};

// Create a section for search terms to be included.
const createIncludeExcludeFieldset = (type: IncludeExclude, filterContainer: HTMLDivElement) => {
    const div = document.createElement("div");

    const fieldset = document.createElement("fieldset");
    fieldset.className = "filter-category";
    fieldset.id = `${type}-filter-container`;
    const legend = document.createElement("legend");
    legend.textContent = type;

    const menu = document.createElement("select");

    const options = [
        ["default", "Add..."],
        ["nationality", "Nationality"],
        ["club-contracted", "Club Contracted"],
        ["club-playing", "Club Playing"],
        ["comp-contracted", "Competition Contracted"],
        ["comp-playing", "Competition Playing"],
        ["nation-contracted", "Nation Contracted"],
        ["nation-playing", "Nation Playing"],
    ];

    for (const optionData of options) {
        const option = document.createElement("option");
        option.value = optionData[0];
        option.textContent = optionData[1];
        menu.appendChild(option);
    }

    menu.onchange = () => {
        addCriterium(type, menu, fieldset);
        menu.value = "default";

        // Give the backend time before recalculating columns.
        setTimeout(updateFilterColumns, 50);
    };

    fieldset.appendChild(legend);
    div.append(menu, fieldset);

    filterContainer.appendChild(div);
};

// Choose the criterium based on what is selected in the menu.
const chooseCriterium = (menu: HTMLSelectElement): [string, string] => {
    const criterium = menu.value;
    const name = menu.selectedOptions[0].textContent;
    switch (criterium) {
        case "nationality":
            return ["get_nations", name];

        case "club-contracted":
            return ["get_clubs", name];

        case "club-playing":
            return ["get_clubs", name];

        case "comp-contracted":
            return ["get_comps", name];

        case "comp-playing":
            return ["get_comps", name];

        case "nation-contracted":
            return ["get_nations", name];

        case "nation-playing":
            return ["get_nations", name];
    }
    return ["", ""];
}

// Add either include or exclude element.
const addCriterium = async (type: IncludeExclude, menu: HTMLSelectElement, container: HTMLFieldSetElement): Promise<HTMLSelectElement | undefined> => {
    const [funcName, name] = chooseCriterium(menu);
    return autoAddCriterium(type, funcName, name, menu.value, container);
};

// Add a criterium element without regard for the selection menu.
const autoAddCriterium = async (type: IncludeExclude, funcName: string, name: string, criterium: string, container: HTMLFieldSetElement): Promise<HTMLSelectElement | undefined> => {
    const div = document.createElement("div");
    div.className = "criterium-container";

    const typeLowerCase = type.toLowerCase();

    const label = document.createElement("label");
    label.textContent = name;

    const filter = document.createElement("input");
    filter.type = "text";
    filter.className = "text-filter";

    const delButton = document.createElement("button");
    delButton.textContent = "Delete";

    let select = await createSelect(funcName);
    if (select === undefined) {
        return undefined;
    }

    select.className = `${typeLowerCase}-${criterium}`;

    filter.oninput = () => {
        searchFilter(filter, select);
    };

    delButton.onclick = () => {
        div.remove();
        updateFilterColumns();
    };

    div.append(label, select, filter, delButton);
    container.appendChild(div);
    filter.select();

    return select;
}

// The function for a search filter.
const searchFilter = (filter: HTMLInputElement, select: HTMLSelectElement) => {
    const text = filter.value.toLowerCase();
    let chosen = false;
    for (const o of select.children) {
        const option = o as HTMLOptionElement;
        if (option.textContent.toLowerCase().includes(text)) {
            option.style.display = "";
            if (!chosen) {
                select.value = option.value;
                chosen = true;
            }
        }
        else {
            option.style.display = "none";
        }
    }
};

const createSelect = async (fn: string): Promise<HTMLSelectElement> => {
    const select = document.createElement("select");
    const data = await invoke(fn) as [number, string][];
    for (const item of data) {
        const option = document.createElement("option");
        option.value = item[0].toString();
        option.textContent = item[1];
        select.appendChild(option);
    }

    return select;
};

// Create a radio group with three options.
const createEitherYesNo = (filterMenu: HTMLFieldSetElement, title: string, name: string) => {
    //
    const div = document.createElement("div");
    const text = document.createTextNode(title);

    const labelEither = document.createElement("label");
    labelEither.htmlFor = `${name}-either`;
    labelEither.textContent = "Either";
    const either = document.createElement("input");
    either.type = "radio";
    either.id = `${name}-either`;
    either.value = `${name}-either`;
    either.name = name;
    either.checked = true;

    const labelYes = document.createElement("label");
    labelYes.htmlFor = `${name}-yes`;
    labelYes.textContent = "Yes";
    const yes = document.createElement("input");
    yes.type = "radio";
    yes.id = `${name}-yes`;
    yes.value = `${name}-yes`;
    yes.name = name;

    const labelNo = document.createElement("label");
    labelNo.htmlFor = `${name}-no`;
    labelNo.textContent = "No";
    const no = document.createElement("input");
    no.type = "radio"
    no.id = `${name}-no`;
    no.value = `${name}-no`;
    no.name = name;

    div.append(text, document.createElement("br"), either, labelEither, yes, labelYes, no, labelNo);
    filterMenu.appendChild(div);
};

// Create a filter for birth year.
const createBirthYearFilter = (filterMenu: HTMLFieldSetElement) => {
    const div = document.createElement("div");

    const label = document.createElement("label");
    label.textContent = "Birth Year";

    const inputEarliest = document.createElement("input");
    inputEarliest.type = "number";
    inputEarliest.id = "earliest-birth-year";
    inputEarliest.className = "year";

    const inputLatest = document.createElement("input");
    inputLatest.type = "number";
    inputLatest.id = "latest-birth-year";
    inputLatest.className = "year";

    div.append(label, inputEarliest, document.createTextNode(" - "), inputLatest);
    filterMenu.appendChild(div);
};

// Update the birth year filters according to the settings.
const updateBirthYearFilter = (filterSettings: FilterSettings) => {
    (document.querySelector("#earliest-birth-year") as HTMLInputElement).value = filterSettings.birth_years[0].toString();
    (document.querySelector("#latest-birth-year") as HTMLInputElement).value = filterSettings.birth_years[1].toString();
};

// Update the radio buttons.
const updateRadioButton = (title: string, setting: boolean | null) => {
    (document.querySelector(`#${title}-yes`) as HTMLInputElement).checked = setting === true;
    (document.querySelector(`#${title}-no`) as HTMLInputElement).checked = setting === false;
    (document.querySelector(`#${title}-either`) as HTMLInputElement).checked = setting === null;
};

// Add include/exclude fields in the filters.
const addIncludeExcludeFields = async (includeExclude: IncludeExclude, type: string, settings: number[]) => {
    let container = document.querySelector(`#${includeExclude}-filter-container`) as HTMLFieldSetElement;
    let data: { [id: string]: string } = {
        "Nationality": "get_nations",
        "Club Contracted": "get_clubs",
        "Club Playing": "get_clubs",
        "Competition Contracted": "get_comps",
        "Competition Playing": "get_comps",
        "Nation Contracted": "get_nations",
        "Nation Playing": "get_nations",
    };

    let typeConverted = type.toLowerCase().replace(" ", "-").replace("competition", "comp");
    for (const id of settings) {
        let element = await autoAddCriterium(includeExclude, data[type], type, typeConverted, container) as HTMLSelectElement;
        element.value = id.toString();
    }
}


// Get undefined, true or false from a three-option radio group.
const getEitherYesNo = (name: string): boolean | null => {
    if ((document.getElementById(`${name}-yes`) as HTMLInputElement).checked) {
        return true;
    }

    if ((document.getElementById(`${name}-no`) as HTMLInputElement).checked) {
        return false;
    }

    return null;
};

// Apply the filters.
export const applyFilters = async () => {
    let filterSettings: FilterSettings = {
        birth_years: [
            Number((document.getElementById("earliest-birth-year") as HTMLInputElement).value),
            Number((document.getElementById("latest-birth-year") as HTMLInputElement).value),
        ],
        national_team_check: getEitherYesNo("can-play-for-country"),
        second_nationality_check: getEitherYesNo("second-nationality"),
        declared_check: getEitherYesNo("has-declared"),
        include_nationalities: [],
        exclude_nationalities: [],
        include_clubs_contracted: [],
        exclude_clubs_contracted: [],
        include_clubs_playing: [],
        exclude_clubs_playing: [],
        include_comps_contracted: [],
        exclude_comps_contracted: [],
        include_comps_playing: [],
        exclude_comps_playing: [],
        include_nations_contracted: [],
        exclude_nations_contracted: [],
        include_nations_playing: [],
        exclude_nations_playing: [],
    };

    for (const element of document.getElementsByClassName("include-nationality")) {
        filterSettings.include_nationalities.push(Number((element as HTMLSelectElement).value));
    }

    for (const element of document.getElementsByClassName("exclude-nationality")) {
        filterSettings.exclude_nationalities.push(Number((element as HTMLSelectElement).value));
    }

    for (const element of document.getElementsByClassName("include-club-contracted")) {
        filterSettings.include_clubs_contracted.push(Number((element as HTMLSelectElement).value));
    }

    for (const element of document.getElementsByClassName("exclude-club-contracted")) {
        filterSettings.exclude_clubs_contracted.push(Number((element as HTMLSelectElement).value));
    }

    for (const element of document.getElementsByClassName("include-club-playing")) {
        filterSettings.include_clubs_playing.push(Number((element as HTMLSelectElement).value));
    }

    for (const element of document.getElementsByClassName("exclude-club-playing")) {
        filterSettings.exclude_clubs_playing.push(Number((element as HTMLSelectElement).value));
    }

    for (const element of document.getElementsByClassName("include-comp-contracted")) {
        filterSettings.include_comps_contracted.push(Number((element as HTMLSelectElement).value));
    }

    for (const element of document.getElementsByClassName("exclude-comp-contracted")) {
        filterSettings.exclude_comps_contracted.push(Number((element as HTMLSelectElement).value));
    }

    for (const element of document.getElementsByClassName("include-comp-playing")) {
        filterSettings.include_comps_playing.push(Number((element as HTMLSelectElement).value));
    }

    for (const element of document.getElementsByClassName("exclude-comp-playing")) {
        filterSettings.exclude_comps_playing.push(Number((element as HTMLSelectElement).value));
    }

    for (const element of document.getElementsByClassName("include-nation-contracted")) {
        filterSettings.include_nations_contracted.push(Number((element as HTMLSelectElement).value));
    }

    for (const element of document.getElementsByClassName("exclude-nation-contracted")) {
        filterSettings.exclude_nations_contracted.push(Number((element as HTMLSelectElement).value));
    }

    for (const element of document.getElementsByClassName("include-nation-playing")) {
        filterSettings.include_nations_playing.push(Number((element as HTMLSelectElement).value));
    }

    for (const element of document.getElementsByClassName("exclude-nation-playing")) {
        filterSettings.exclude_nations_playing.push(Number((element as HTMLSelectElement).value));
    }

    await fetchPlayers(filterSettings);

    // Re-enable the scrollbar.
    document.body.style.overflow = "";
}

const onApplyFiltersButtonClick = (filterMenu: HTMLDivElement, filterEffect: HTMLDivElement, _filterContainer: HTMLDivElement) => {
    applyFilters();

    //FILTER_CACHE = filterContainer.innerHTML;
    filterMenu.style.display = "none";
    filterEffect.style.display = "none";

    // Remove the search texts.
    for (const filter of document.getElementsByClassName("text-filter")) {
        const f = filter as HTMLInputElement;
        f.value = "";
    }
};

// Update the filter widths.
const updateFilterColumns = () => {
    const filterContainer = document.getElementById("filter-container") as HTMLDivElement;
    filterContainer.style.gridTemplateColumns = "";

    let largestColumn = 0.0;
    for (const category of document.getElementsByClassName("filter-category")) {
        if (category.tagName === "DIV") {
            continue;
        }

        const cat = category as HTMLFieldSetElement;
        cat.style.gridTemplateColumns = "";
        const columnWidth = calculateColumnWidth(cat);
        if (columnWidth > largestColumn) {
            largestColumn = columnWidth;
        }
    }

    filterContainer.style.gridTemplateColumns = `repeat(auto-fit, minmax(${largestColumn + 30}px, 1fr))`;
};

// Calculate the minimum column width for a given grid.
const calculateColumnWidth = (grid: HTMLFieldSetElement): number => {
    let largestColumn = 0.0;
    for (const child of grid.children) {
        if (child.tagName === "LEGEND") {
            continue;
        }

        const width = child.getBoundingClientRect().width;
        if (width > largestColumn) {
            largestColumn = width;
        }
    }

    grid.style.gridTemplateColumns = `repeat(auto-fit, minmax(${largestColumn}px, 1fr))`;
    return largestColumn;
};