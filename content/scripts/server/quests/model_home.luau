-- The model home (working text): number 9 is mown, dusted and laid for dinner every morning, and has been for years.
-- Gus asks you to look; the Hostess is a Line Company estate unit; Fabrication 10 opens her service panel; Gus gets the tag.
-- var.model_home: 0 not heard, 1 asked to look, 2 met the Hostess, 3 panel opened and tag taken, 4 reported.

on_npc("npc.acres_guard", "Talk to", function()
    local state = var("var.model_home")
    if state == 0 then
        say("Barrier's broken. I'm the barrier.")
        say("Number nine. Nobody's lived there since before my time. Every morning: lawn mown, table laid.")
        say("I log it. Nobody reads the log. Would you look? Someone should.")
        if options("I'll look.", "Not my lawn.") == 1 then
            set_var("var.model_home", 1)
            say("The blue one, north side. Don't step on anything.")
        else
            say("Nobody's is. That's the trouble.")
        end
    elseif state == 1 or state == 2 then
        say("Number nine. The blue one, north side. Don't step on anything.")
    elseif state == 3 then
        if not has("item.service_tag") then
            say("You said there was a tag. I'll need it for the log.")
            return
        end
        say("A brass tag. 'Line Co. Estates.' Billed to the junction depot, you say.")
        say("Every month. For eleven years. Well. I'll log it.")
        local pick = options("Keep her running. She's harmless.", "Someone should switch her off.")
        if not exchange({ take = { ["item.service_tag"] = 1 }, give = { ["item.scrip"] = 50 } }) then
            say("Hands full. Come back; the reporting fee is in coins.")
            return
        end
        set_var("var.model_home", 4)
        message("Gus logs it, and pays you 50 Scrip from a tin.")
        if pick == 1 then
            say("Then she'll lay another table tomorrow. I'll let her.")
        else
            say("Switch her off? Nobody here has the authority. That's the whole estate.")
        end
    else
        say("Table laid every morning. Now I know who by. I don't feel better.")
    end
end)

on_npc("npc.model_home_hostess", "Talk to", function()
    local state = var("var.model_home")
    say("Welcome home. Dinner is at seven. The family is running a little late.")
    if state == 0 then
        say("May I take your coat?")
        return
    end
    if state == 1 then
        set_var("var.model_home", 2)
        say("The table is laid for four. It has been laid for four for some time.")
    end
    while true do
        local panel: string | Option = { text = "Open her service panel.", locked = "Needs Fabrication 10" }
        if level_of("stat.fabrication") >= 10 then
            panel = "Open her service panel."
        end
        local pick = options("Who sent you?", "How long have you been waiting?", panel, "Goodbye.")
        if pick == 1 then
            say("The estate office. They say the family will be along. I keep the house ready.")
        elseif pick == 2 then
            say("I stopped counting at four thousand mornings. The mornings kept coming.")
        elseif pick == 3 then
            if state >= 4 or (state == 3 and owns("item.service_tag")) then
                say("It is only a panel. Please do mind the apron.")
            elseif exchange({ give = { ["item.service_tag"] = 1 } }) then
                set_var("var.model_home", 3)
                message(
                    "Behind the panel is a brass tag: LINE CO. ESTATES, UNIT 14. A monthly invoice is clipped to it."
                )
                say("Do you need the tag? It is the only one I have. The family will want her... me... tidy.")
                return
            else
                say("Your hands are full. Please put something down.")
            end
        else
            say("Do come again. The family so enjoys visitors.")
            return
        end
    end
end)
