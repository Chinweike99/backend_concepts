battery_level = 85
battery_level = "eighty-five"

inverter_id: str = "INV-001"
voltage: float = 230.5
is_online: bool = True
panel_codes: list[string] = ["SP-100", "SP-200"]


# Functions with Type Hints
def calculate_watts(volts: float, amps: float) -> float:
    return volts * amps

power: float = calculate_watts(230.0, 4.5)
print(f"Inverter {inverter_id} is generating {power}W")



from dataclasses import dataclass

raw_telemetry: dict[str, float | str] = {
            "inverter_id": "INV-001",
            "battery_pct": 78.8,
            "load_watts": 1200.0
        }

print(raw_telemetry["battery_pct"])


@dataclass
class InverterState:
    inverter_id: str
    battery_pct: float
    is_active: bool = True


unit_1 = InverterState(inverter_id="INV-001", battery_pct=78.5)
print(unit_1)

