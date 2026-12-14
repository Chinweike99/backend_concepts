from fastapi import FastAPI, HTTPException
from pydantic import BaseModel, Field


app = FastAPI(title="Energy AI & Analytics service")

class BatteryPredictionRequest(BaseModel):
    inverter_id: str
    battery_capacity_wh: float = Field(gt=0)  # e.g., 5000.0 Wh (5kWh)
    battery_pct: float = Field(ge=0.0, le=100.0)
    current_load_watts: float = Field(ge=0.0)

class BatteryPredictionResponse(BaseModel):
    inverter_id: str
    remaining_wh: float
    estimated_hours_left: float
    warning_level: str

@app.get("/health")
async def health_check():
    return {"status": "online", "service": "python-analytics"}


# 4. Prediction Endpoint (POST)
@app.post("/predict/runtime", response_model=BatteryPredictionResponse)
async def predict_battery_runtime(payload: BatteryPredictionRequest):
    # Prevent division by zero if no appliances are running
    if payload.current_load_watts == 0:
        raise HTTPException(status_code=400, detail="Load watts must be greater than 0 to estimate drain.")

    remaining_wh = payload.battery_capacity_wh * (payload.battery_pct / 100.0)
    hours_left = round(remaining_wh / payload.current_load_watts, 2)

    # Determine status label
    status = "NORMAL"
    if hours_left < 1.0:
        status = "CRITICAL_SHUTDOWN_SOON"
    elif hours_left < 3.0:
        status = "LOW_BATTERY"

    return BatteryPredictionResponse(
        inverter_id=payload.inverter_id,
        remaining_wh=remaining_wh,
        estimated_hours_left=hours_left,
        warning_level=status
    )


