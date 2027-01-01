LUAGUI_NAME = "DropLight QoL Starter"
LUAGUI_AUTH = "DropLight"
LUAGUI_DESC = "Minimal Steam detection template for OpenKH LuaBackend (KH Dream Drop Distance HD). Add your own hooks safely."

local IS_STEAM_ADDR = 0x7F7041
local STEAM_SIG = 0x7265737563697065
local active = false

function _OnInit()
  if ReadLong(IS_STEAM_ADDR) == STEAM_SIG then
    active = true
    ConsolePrint("DropLight QoL Starter: KH3D Steam detected.")
  else
    ConsolePrint("DropLight QoL Starter: Steam signature not found.")
  end
end

function _OnFrame()
  if not active then return end
end
