-- Valtrix: what the app asks the loaded Path of Building for. Loaded once after the
-- engine starts; every function works on the build last given to VX.load.
--
-- Numbers come from Path of Building's own calculation (`calcsTab`), the same as its
-- sidebar, item tooltips, node power and gem sorting.

VX = {}

local TYPES = { "Physical", "Lightning", "Cold", "Fire", "Chaos" }
local HIT_TYPES = { "Physical", "Fire", "Cold", "Lightning", "Chaos" }

local function num(v)
	v = tonumber(v) or 0
	if v ~= v or v == math.huge or v == -math.huge then return 0 end
	return v
end

local function plain(s)
	s = tostring(s or "")
	s = s:gsub("%^x%x%x%x%x%x%x", ""):gsub("%^%d", "")
	return s
end

local function calcs() return build.calcsTab end

local function rebuild()
	build.buildFlag = true
	calcs():BuildOutput()
end

-- Main-skill damage (with minions) and the defences from one output table.
local function snap(o)
	o = o or {}
	local m = o.Minion
	return {
		dps = num(o.CombinedDPS) + (m and num(m.CombinedDPS) or 0),
		full_dps = num(o.FullDPS),
		life = num(o.Life),
		es = num(o.EnergyShield),
		mana = num(o.Mana),
		spirit = num(o.Spirit),
		armour = num(o.Armour),
		evasion = num(o.Evasion),
		ehp = num(o.TotalEHP),
		fire = num(o.FireResist),
		cold = num(o.ColdResist),
		lightning = num(o.LightningResist),
		chaos = num(o.ChaosResist),
		block = num(o.EffectiveBlockChance),
		move = num(o.EffectiveMovementSpeedMod),
		str = num(o.Str),
		dex = num(o.Dex),
		int = num(o.Int),
	}
end

-- Average hit per damage type. Attacks keep their numbers per hand.
local function hit_parts(o)
	local hands = {}
	if o.MainHand then hands[#hands + 1] = o.MainHand end
	if o.OffHand then hands[#hands + 1] = o.OffHand end
	if #hands == 0 then hands[1] = o end
	local parts = {}
	for i, t in ipairs(TYPES) do
		local v = 0
		for _, h in ipairs(hands) do v = v + num(h[t .. "HitAverage"]) end
		parts[i] = v / #hands
	end
	return parts
end

-- Config changes made in the app (session only, not saved to the build).
local function apply_config(changes)
	if not changes then return end
	local input = build.configTab.input
	local vars = {}
	for _, v in ipairs(require("Modules.ConfigOptions")) do
		if v.var then vars[v.var] = v end
	end
	for var, value in pairs(changes) do
		local v = vars[var]
		-- List values arrive as text; Path of Building's own may be numbers.
		if v and v.type == "list" then
			for _, o in ipairs(v.list) do
				if tostring(o.val) == tostring(value) then value = o.val end
			end
		end
		input[var] = value
	end
	build.configTab:BuildModList()
end

function VX.load(xml, config)
	loadBuildFromXML(xml, "Valtrix")
	if not build or not build.calcsTab then error("the build did not load") end
	VX.mainGroup = build.mainSocketGroup
	VX.weaponSet = build.itemsTab.activeItemSet.weaponSet
	apply_config(config)
	rebuild()
end

-- The weapon sets with a weapon in them (set 1 always).
local function weapon_sets()
	local sets = { 1 }
	local itemSet = build.itemsTab.activeItemSet
	for set = 2, 3 do
		for _, slot in ipairs({ "Weapon 1", "Weapon 2" }) do
			local s = itemSet[weaponSetSlotName(slot, set)]
			if s and (s.selItemId or 0) ~= 0 then
				sets[#sets + 1] = set
				break
			end
		end
	end
	return sets
end

-- Every skill group as if it were the main skill, once per weapon set it is used in.
function VX.groups()
	local groups = build.skillsTab.socketGroupList
	local itemSet = build.itemsTab.activeItemSet
	local out = {}
	for _, set in ipairs(weapon_sets()) do
		itemSet.weaponSet = set
		for i, g in ipairs(groups) do
			if build.skillsTab:GetSocketGroupWeaponSet(g) == set then
				local r = { index = i, set = set, label = plain(g.displayLabel or g.label or "") }
				build.mainSocketGroup = i
				local ok, err = pcall(rebuild)
				if ok then
					local o = calcs().mainOutput or {}
					local active = calcs().mainEnv and calcs().mainEnv.player.mainSkill
					r.skill = active and active.activeEffect and active.activeEffect.grantedEffect
						and active.activeEffect.grantedEffect.name or ""
					r.total = num(o.TotalDPS)
					r.combined = num(o.CombinedDPS)
					r.dot = num(o.TotalDot)
					r.ignite = num(o.IgniteDPS)
					r.bleed = num(o.BleedDPS)
					r.poison = num(o.PoisonDPS)
					r.hit = hit_parts(o)
					local minion = calcs().mainEnv and calcs().mainEnv.minion
					r.minion = minion and minion.output and num(minion.output.TotalDPS) or 0
				else
					r.error = plain(err)
				end
				out[#out + 1] = r
			end
		end
	end
	itemSet.weaponSet = VX.weaponSet
	build.mainSocketGroup = VX.mainGroup
	rebuild()
	return out
end

-- Defences of the build as saved (main skill, active weapon set).
function VX.defence()
	local o = calcs().mainOutput or {}
	local max_hit = {}
	for i, t in ipairs(HIT_TYPES) do max_hit[i] = num(o[t .. "MaximumHitTaken"]) end
	return {
		stats = snap(o),
		max_hit = max_hit,
		phys_reduction = num(o.PhysicalDamageReduction),
		evade = num(o.EvadeChance) > 0 and num(o.EvadeChance) or num(o.MeleeEvadeChance),
		deflect = num(o.DeflectChance),
		spell_block = num(o.EffectiveSpellBlockChance),
		resist_over = {
			num(o.FireResistOverCap), num(o.ColdResistOverCap),
			num(o.LightningResistOverCap), num(o.ChaosResistOverCap),
		},
		life_regen = num(o.LifeRegenRecovery),
		es_regen = num(o.EnergyShieldRegenRecovery),
		net_regen = num(o.TotalNetRegen),
		life_unreserved = num(o.LifeUnreserved),
		mana_unreserved = num(o.ManaUnreserved),
		spirit_unreserved = num(o.SpiritUnreserved),
	}
end

-- An item (game text) in each slot it fits, against what is there now.
function VX.item(text)
	local item = new("Item"):Item(text)
	if not item.base then error("Path of Building does not know this item") end
	item:NormaliseQuality()
	item:BuildModList()
	local items = build.itemsTab
	local calcFunc, base = calcs():GetMiscCalculator()
	local weaponSet = calcs().mainEnv and calcs().mainEnv.weaponSet or items.activeItemSet.weaponSet
	local out = { base = snap(base), slots = {} }
	for slotName, slot in pairs(items.slots) do
		local shown = slot.weaponSet or (type(slot.shown) ~= "function" or slot.shown())
		if items:IsItemValidForSlot(item, slotName) and not slot.inactive
			and (not slot.weaponSet or slot.weaponSet == weaponSet) and shown then
			local current = items.items[slot.selItemId]
			local ok, o = pcall(calcFunc, { repSlotName = slotName, repItem = item }, false)
			if ok then
				out.slots[#out.slots + 1] = {
					slot = slotName,
					replaced = current and plain(current.name) or nil,
					stats = snap(o),
				}
			end
		end
	end
	table.sort(out.slots, function(a, b) return a.slot < b.slot end)
	return out
end

-- Allocating each passive one at a time (single-node power, for a heat map) and whole
-- paths of up to `path_depth` points (for "best next points").
function VX.nodes(max_depth, path_depth)
	local spec = build.spec
	local calcFunc, base = calcs():GetMiscCalculator()
	local granted = calcs().mainEnv and calcs().mainEnv.grantedPassives or {}
	local cache = {}
	local nodes, paths = {}, {}
	for id, node in pairs(spec.nodes) do
		local dist = node.pathDist or 1000
		if not node.alloc and node.modKey and node.modKey ~= "" and not granted[id]
			and not node.ascendancyName and not node.isAttribute and dist <= max_depth then
			local key = node.modKey .. "|" .. tostring(node.type)
			local o = cache[key]
			if not o then
				local ok, r = pcall(calcFunc, { addNodes = { [node] = true } }, false)
				o = ok and snap(r) or false
				cache[key] = o
			end
			if o then
				nodes[#nodes + 1] = { id = id, name = plain(node.dn), kind = tostring(node.type), dist = dist, stats = o }
				if node.path and dist <= path_depth and dist > 1 then
					local add = {}
					for _, p in pairs(node.path) do add[p] = true end
					local ok, r = pcall(calcFunc, { addNodes = add }, false)
					if ok then
						local ids = {}
						for _, p in pairs(node.path) do ids[#ids + 1] = p.id end
						paths[#paths + 1] = { id = id, name = plain(node.dn), kind = tostring(node.type), dist = dist, nodes = ids, stats = snap(r) }
					end
				elseif dist == 1 then
					paths[#paths + 1] = { id = id, name = plain(node.dn), kind = tostring(node.type), dist = 1, nodes = { id }, stats = o }
				end
			end
		end
	end
	return { base = snap(base), nodes = nodes, paths = paths }
end

local function families(grantedEffect)
	local f = {}
	for _, name in ipairs(grantedEffect.gemFamily or {}) do f[name] = true end
	return f
end

-- Support gems for skill group `index`: what each socketed support adds (by turning it
-- off) and what each compatible support would add.
function VX.supports(index)
	local group = build.skillsTab.socketGroupList[index]
	if not group then error("no such skill group") end
	build.mainSocketGroup = index
	rebuild()
	local calcFunc, base = calcs():GetMiscCalculator()
	local fast = { nodeAlloc = true, requirementsItems = true, requirementsGems = true, skipEHP = true }
	local actives = group.displaySkillList or {}
	local have, haveFamily = {}, {}
	local current = {}
	local supportCount = 0
	for _, gem in ipairs(group.gemList) do
		local ge = gem.gemData and gem.gemData.grantedEffect
		if ge and ge.support then
			supportCount = supportCount + 1
			have[gem.gemData.name] = true
			for f in pairs(families(ge)) do haveFamily[f] = true end
			if gem.enabled ~= false then
				gem.enabled = false
				local ok, o = pcall(calcFunc, nil, false, fast)
				gem.enabled = true
				if ok then current[#current + 1] = { name = gem.gemData.name, stats = snap(o) } end
			end
		end
	end
	local candidates = {}
	for gemId, gemData in pairs(build.data.gems) do
		local ge = gemData.grantedEffect
		if ge and ge.support and not ge.legacy and not ge.fromItem and not have[gemData.name] then
			local clash = false
			for f in pairs(families(ge)) do if haveFamily[f] then clash = true end end
			local fits = false
			for _, active in ipairs(actives) do
				if calcLib.canGrantedEffectSupportActiveSkill(ge, active) then fits = true break end
			end
			if fits and not clash then
				local gem = {
					level = gemData.naturalMaxLevel or 1, quality = 0, count = 1, enabled = true,
					enableGlobal1 = true, enableGlobal2 = true, gemId = gemData.id,
					nameSpec = gemData.name, skillId = gemData.grantedEffectId, gemData = gemData,
				}
				local list = group.gemList
				list[#list + 1] = gem
				local ok, o = pcall(calcFunc, nil, false, fast)
				list[#list] = nil
				if ok then candidates[#candidates + 1] = { name = gemData.name, stats = snap(o) } end
			end
		end
	end
	build.mainSocketGroup = VX.mainGroup
	rebuild()
	return { base = snap(base), supports = supportCount, current = current, candidates = candidates }
end

-- The calculation options Path of Building shows for this build (yes/no and lists).
function VX.config()
	local ct = build.configTab
	local out = {}
	local section = ""
	for _, v in ipairs(require("Modules.ConfigOptions")) do
		if v.section then
			section = plain(v.section)
		elseif v.var and (v.type == "check" or v.type == "list") then
			local ctrl = ct.varControls[v.var]
			local shown = false
			if ctrl then
				if type(ctrl.shown) == "function" then
					local ok, s = pcall(ctrl.shown)
					shown = ok and s
				else
					shown = ctrl.shown ~= false
				end
			end
			if shown then
				local value = ct.input[v.var]
				local e = { var = v.var, label = plain(v.label), section = section, kind = v.type }
				if v.type == "check" then
					e.on = value == true
				else
					e.value = tostring(value or (v.list[v.defaultIndex or 1] or {}).val or "")
					e.options = {}
					for _, o in ipairs(v.list) do
						e.options[#e.options + 1] = { val = tostring(o.val), label = plain(o.label) }
					end
				end
				out[#out + 1] = e
			end
		end
	end
	return out
end

-- Changes calculation options (`{ var = value }`), then the caller asks again.
function VX.set_config(changes)
	apply_config(changes)
	rebuild()
end
