pub struct AirflowReqWorkers{
    pub workers: u32,  
    pub elevation: u32,
}

pub struct AirflowReqTimber{
    pub timber_consumption: f64,
    pub production: f64,
}

pub struct AirflowReqTemp{
    pub dry_bulb_temp: u32,
    pub working_area: f64,
    pub workings_number: u32,
}

pub struct AirflowReqEquipment{
    pub equipment_count: u32,
    pub equipment_power: f64,
    pub equipment_mech_availability: f64,
    pub equipment_util_factor: f64,
}

impl AirflowReqWorkers{
    pub fn q_work(&self) -> f64{
        let cunsume_factor = if self.elevation < 1500 {3}
            else if self.elevation < 3000 {4}
            else if self.elevation < 4000 {5}
            else {6};

        (self.workers * cunsume_factor) as f64
    }
}

impl AirflowReqTimber{
    pub fn q_timb(&self) -> f64{
        let factor_production = if self.timber_consumption < 0.2 {0.0}
            else if self.timber_consumption < 0.4 {0.6}
            else if self.timber_consumption < 0.7 {1.0}
            else {1.25};

        factor_production * self.production
    }
}

impl AirflowReqTemp{
    pub fn q_temp(&self) -> f64{
        let average_velocity = if self.dry_bulb_temp < 24 {0}
            else {30};

        (average_velocity as f64) * self.working_area * (self.workings_number as f64)
    }
}

impl AirflowReqEquipment{
    pub fn q_equip(&self) -> f64{
        3.0 * self.equipment_power * self.equipment_mech_availability * self.equipment_util_factor * (self.equipment_count as f64)
    }
}