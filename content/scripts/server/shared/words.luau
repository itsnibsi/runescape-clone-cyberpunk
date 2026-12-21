--!strict
-- How the items of a work line are spoken of.

local Words = {}

-- "scrap_steel" as it is spoken of; a raw eel and a cooked eel are both an eel.
function Words.spoken(key: string): string
    local name = string.gsub(key, "^item%.", "")
    name = string.gsub(name, "^raw_", "")
    name = string.gsub(name, "^cooked_", "")
    return (string.gsub(name, "_", " "))
end

-- "an eel", "a pry bar", "nails".
function Words.with_article(name: string): string
    if string.sub(name, -1) == "s" then
        return name
    end
    local article = if string.find(string.sub(name, 1, 1), "[aeiou]") then "an" else "a"
    return article .. " " .. name
end

-- A stat's line with `{item}` or `{a_item}` filled in.
function Words.line(template: string, item: string): string
    local text = string.gsub(template, "{a_item}", Words.with_article(Words.spoken(item)))
    return (string.gsub(text, "{item}", Words.spoken(item)))
end

return Words
