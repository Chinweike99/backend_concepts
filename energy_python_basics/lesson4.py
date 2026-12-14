from pydantic import BaseModel, Field, ValidationError

# Inherit from BaseModel instead of using @dataclass
class InverterTelemetry(BaseModel):
    inverter_id: str  # Fixed: changed from inverter_if

    # Field() lets you add strict rules (e.g, percentage must be 0 to 100)
    battery_pct: float = Field(ge=0.0, le=100.0)
    load_watts: float = Field(ge=0.0)
    is_grid_connected: bool = True

# Valid JSON payload coming from Rust
valid_json = '{"inverter_id": "INV-01", "battery_pct": 88.5, "load_watts": 1450}'  # Fixed: lowercase 'i'

telemetry = InverterTelemetry.model_validate_json(valid_json)
print("Parsed successfully:", telemetry.inverter_id, telemetry.battery_pct)

# 2. Invalid JSON payload (battery > 100 and negative load)
bad_json = '{"inverter_id": "INV-02", "battery_pct": 150.0, "load_watts": -50}'

try:
    InverterTelemetry.model_validate_json(bad_json)
except ValidationError as err:
    print("\nCaught bad hardware data:")
    print(err)


class SolarPanelSpec(BaseModel):
    ref_code: str
    rated_watts: float
    current_output_watts: float

class SystemSnapshot(BaseModel):
    system_id: str
    inverter: InverterTelemetry
    panels: list[SolarPanelSpec]

    # You can add helper methods right inside the model!
    def total_solar_generation(self) -> float:
        return sum(panel.current_output_watts for panel in self.panels)

# Sample nested dictionary (like parsed JSON)
raw_snapshot = {
    "system_id": "HOME-LAGOS-01",
    "inverter": {"inverter_id": "INV-01", "battery_pct": 75.0, "load_watts": 900.0},
    "panels": [
        {"ref_code": "JINKO-550W", "rated_watts": 550.0, "current_output_watts": 480.0},
        {"ref_code": "JINKO-550W", "rated_watts": 550.0, "current_output_watts": 475.0},
    ]
}

snapshot = SystemSnapshot.model_validate(raw_snapshot)
print(f"\nTotal Solar Output: {snapshot.total_solar_generation()}W")

