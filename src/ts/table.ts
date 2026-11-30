import { invoke } from "@tauri-apps/api/core";
import { initialisePaging, PAGE, ROWS_PER_PAGE } from "./paging";
import { FilterSettings } from "./filter";

type Player = {
    visible: boolean,
    forename: string,
    surname: string,
    date_of_birth: [number, number, number],
    positions: number[],
    columns: [string | number],
};

export let PLAYERS: Player[] = [];
export const HEADERS = [
    "",
    "Name",
    "Random",
    "Nation",
    "Second Nation",
    "Age",
    "Birthday",
    "Birth Place",
    "Position",
    "GK Rating",
    "LD Rating",
    "RD Rating",
    "LW Rating",
    "C Rating",
    "RW Rating",
    "GK CA Rating",
    "LD CA Rating",
    "RD CA Rating",
    "LW CA Rating",
    "C CA Rating",
    "RW CA Rating",
    "Club Contracted",
    "Club Playing",
    "Adaptability",
    "Ambition",
    "Determination",
    "Loyalty",
    "Pressure",
    "Professionalism",
    "Sportsmanship",
    "Temperament",
    "Current Ability",
    "Potential Ability",
    "Acceleration",
    "Aggression",
    "Agility",
    "Anticipation",
    "Balance",
    "Bravery",
    "Consistency",
    "Decisions",
    "Dirtiness",
    "Flair",
    "Important Matches",
    "Injury Proneness",
    "Influence",
    "Off The Puck",
    "Natural Fitness",
    "One On Ones",
    "Speed",
    "Passing",
    "Positioning",
    "Reflexes",
    "Stamina",
    "Strength",
    "Teamwork",
    "Versatility",
    "Creativity",
    "Work Rate",
    "GK",
    "LD",
    "RD",
    "LW",
    "C",
    "RW",
    "Agitation",
    "Blocker",
    "Checking",
    "Defensive Role",
    "Deflections",
    "Deking",
    "Faceoffs",
    "Fighting",
    "Glove",
    "Hitting",
    "Offensive Role",
    "Pass Tendency",
    "Pokecheck",
    "Rebound Control",
    "Recovery",
    "Slapshot",
    "Stickhandling",
    "Wristshot",
];

// The rule that determines whether a column is sorted ascending or descending first.
const SORT_RULES: { [id: string]: number } = {
    "": 1,  // Probably no effect.
    "Name": 1,
    "Random": 1,
    "Nation": 1,
    "Second Nation": 1,
    "Age": 1,
    "Birthday": 1,
    "Birth Place": 1,
    "Position": 1,  // No effect.
    "GK Rating": -1,
    "LD Rating": -1,
    "RD Rating": -1,
    "LW Rating": -1,
    "C Rating": -1,
    "RW Rating": -1,
    "GK CA Rating": -1,
    "LD CA Rating": -1,
    "RD CA Rating": -1,
    "LW CA Rating": -1,
    "C CA Rating": -1,
    "RW CA Rating": -1,
    "Club Contracted": 1,
    "Club Playing": 1,
    "Adaptability": -1,
    "Ambition": -1,
    "Determination": -1,
    "Loyalty": -1,
    "Pressure": -1,
    "Professionalism": -1,
    "Sportsmanship": -1,
    "Temperament": -1,
    "Current Ability": -1,
    "Potential Ability": -1,
    "Acceleration": -1,
    "Aggression": -1,
    "Agility": -1,
    "Anticipation": -1,
    "Balance": -1,
    "Bravery": -1,
    "Consistency": -1,
    "Decisions": -1,
    "Dirtiness": -1,
    "Flair": -1,
    "Important Matches": -1,
    "Injury Proneness": -1,
    "Influence": -1,
    "Off The Puck": -1,
    "Natural Fitness": -1,
    "One On Ones": -1,
    "Speed": -1,
    "Passing": -1,
    "Positioning": -1,
    "Reflexes": -1,
    "Stamina": -1,
    "Strength": -1,
    "Teamwork": -1,
    "Versatility": -1,
    "Creativity": -1,
    "Work Rate": -1,
    "GK": -1,
    "LD": -1,
    "RD": -1,
    "LW": -1,
    "C": -1,
    "RW": -1,
    "Agitation": -1,
    "Blocker": -1,
    "Checking": -1,
    "Defensive Role": -1,
    "Deflections": -1,
    "Deking": -1,
    "Faceoffs": -1,
    "Fighting": -1,
    "Glove": -1,
    "Hitting": -1,
    "Offensive Role": -1,
    "Pass Tendency": -1,
    "Pokecheck": -1,
    "Rebound Control": -1,
    "Recovery": -1,
    "Slapshot": -1,
    "Stickhandling": -1,
    "Wristshot": -1,
};

// Get the players from the database.
export const fetchPlayers = async (filterSettings: FilterSettings) => {
    invoke("fetch_players", { "headers": HEADERS, "filterSettings": filterSettings }).then((players) => {
        PLAYERS = players as Player[];
        initialisePaging();
        overwriteTable();
    });
};

// Overwrite existing data in the player table.
export const overwriteTable = () => {
    const tbody = document.getElementById("players") as HTMLTableSectionElement;
    let counter = 0;
    let i = PAGE * ROWS_PER_PAGE;

    while (counter < ROWS_PER_PAGE && i < PLAYERS.length) {
        const player = PLAYERS[i]
        i++;
        if (!player.visible) {
            continue;
        }

        let tr: HTMLTableRowElement;

        // Use an existing row if one exists.
        if (tbody.children.length > counter) {
            tr = tbody.children[counter] as HTMLTableRowElement;
            let td = tr.children[0] as HTMLTableCellElement;
            td.replaceChildren(createVisibilityButton(player));

            for (const [i2, value] of player.columns.entries()) {
                if (i2 === 0) {
                    // Ignore the hiding column.
                    continue;
                }

                td = tr.children[i2] as HTMLTableCellElement;
                td.textContent = getDisplayValue(i2, value);
            }
        }

        // Create a new one if needed.
        else {
            tr = document.createElement("tr");
            tr.appendChild(createVisibilityButtonCell(player));

            for (const [i2, value] of player.columns.entries()) {
                if (i2 === 0) {
                    // Ignore the hiding column.
                    continue;
                }

                tr.appendChild(createCell(getDisplayValue(i2, value)));
            }

            tbody.appendChild(tr);
        }

        counter++;
    }

    // Remove possible unused rows.
    while (counter < tbody.children.length) {
        tbody.removeChild(tbody.lastChild as Node);
    }
};

const createVisibilityButtonCell = (player: Player): HTMLTableCellElement => {
    const td = document.createElement("td");
    td.appendChild(createVisibilityButton(player));
    return td;
};

// Create a visibility button for the given player.
const createVisibilityButton = (player: Player): HTMLButtonElement => {
    const button = document.createElement("button");
    button.textContent = "X";
    button.onclick = () => {
        player.visible = false;
        overwriteTable();
    }
    return button;
};

// Get the value as a displayable one.
const getDisplayValue = (index: number, value: string | number): string => {
    const headerName = HEADERS[index];

    const percentageRatings = [
        "GK Rating",
        "LD Rating",
        "RD Rating",
        "LW Rating",
        "C Rating",
        "RW Rating",
    ];

    const caRatings = [
        "GK CA Rating",
        "LD CA Rating",
        "RD CA Rating",
        "LW CA Rating",
        "C CA Rating",
        "RW CA Rating",
    ];

    if (percentageRatings.indexOf(headerName) !== -1 || caRatings.indexOf(headerName) !== -1) {
        let num = value as number;
        if (num === -1.0) {
            return "";
        }

        if (percentageRatings.indexOf(headerName) !== -1) {
            num *= 100;
        }

        return `${num.toFixed(2)}`;
    }

    return value.toString();
};

// Sort the table.
export const sortTable = (n: number) => {
    const columnName = (document.getElementById("headers") as HTMLTableRowElement).children[n].textContent;
    const originalSortRule = SORT_RULES[columnName];

    // 1 = ascending first, -1 = descending first.
    let sortRule = originalSortRule;
    const before = JSON.stringify(PLAYERS);

    do {
        if (columnName === "Name") {
            sortName(sortRule);
        }

        else if (columnName === "Position") {
            sortPosition(sortRule);
        }

        else if (columnName === "Birthday") {
            sortBirthday(sortRule);
        }

        else if (columnName === "Age") {
            sortBirthday(sortRule * -1);
        }

        else if (
            columnName === "GK Rating" ||
            columnName === "LD Rating" ||
            columnName === "RD Rating" ||
            columnName === "LW Rating" ||
            columnName === "C Rating" ||
            columnName === "RW Rating"
        ) {
            sortGeneric(sortRule, n, -1.0);
        }

        else {
            sortGeneric(sortRule, n, "");
        }

        // Check if anything changed.
        if (before !== JSON.stringify(PLAYERS)) {
            overwriteTable();
            break;
        }

        sortRule *= -1;
    } while (sortRule !== originalSortRule);
};

// Sort by the player name.
const sortName = (sortRule: number) => {
    PLAYERS.sort((a, b) => {
        if (a.surname < b.surname) {
            return -1 * sortRule;
        }

        if (b.surname < a.surname) {
            return 1 * sortRule;
        }

        if (a.forename < b.forename) {
            return -1 * sortRule;
        }

        if (b.forename < a.forename) {
            return 1 * sortRule;
        }

        return 0;
    });
};

// Sort by the player position.
const sortPosition = (sortRule: number) => {
    PLAYERS.sort((a, b) => {
        for (let i = 0; i < 6; i++) {
            const a_pos = a.positions[i];
            const b_pos = b.positions[i];

            if (a_pos === undefined && b_pos === undefined) {
                break;
            }

            if (a_pos === b_pos) {
                continue;
            }

            if (a_pos === undefined && b_pos !== undefined) {
                return -1 * sortRule;
            }

            if (b_pos === undefined && a_pos !== undefined) {
                return 1 * sortRule;
            }

            return (a_pos - b_pos) * sortRule;
        }

        return 0;
    });
};

const sortBirthday = (sortRule: number) => {
    PLAYERS.sort((a, b) => {
        let diff = a.date_of_birth[0] - b.date_of_birth[0];
        if (diff !== 0) {
            return diff * sortRule;
        }

        diff = a.date_of_birth[1] - b.date_of_birth[1];
        if (diff !== 0) {
            return diff * sortRule;
        }

        return (a.date_of_birth[2] - b.date_of_birth[2]) * sortRule;
    });
};

// The generic sorting.
const sortGeneric = (sortRule: number, n: number, emptyColumn: string | number) => {
    PLAYERS.sort((a, b) => {
        const aCol = a.columns[n];
        const bCol = b.columns[n];

        if (aCol === bCol) {
            return 0;
        }

        // Make the empty columns always show up last.
        if (aCol === emptyColumn) {
            return 1;
        }

        if (bCol === emptyColumn) {
            return -1;
        }

        if (aCol < bCol) {
            return -1 * sortRule;
        }

        // if (bCol < aCol) {
            return sortRule;
        // }
    });
}

const createCell = (content: string): HTMLTableCellElement => {
    const td = document.createElement("td");
    td.textContent = content;

    return td;
};