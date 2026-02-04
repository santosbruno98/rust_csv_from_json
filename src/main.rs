use csv::Writer;
use hdf5::{Dataset, File, Group};
use ndarray::Array3;
use std::error::Error;

const HDF5_FILE_PATH: &str = "/data/input/hdf5/2025-04-27_18-31-54.hdf5";
const OUTPUT_DIR: &str = "/data/output";

fn main() -> Result<(), Box<dyn Error>> {
    let file = File::open(HDF5_FILE_PATH)?;
    let group_names = get_group_names(&file)?;
    
    for group_name in &group_names {
        if group_name == "Trace" || group_name == "Electrical" {
            continue;
        }
        
        let group = file.group(group_name)?;
        
        if let Ok(subgroup) = group.group("TemperatureHumidity") {
            let members = subgroup.member_names()?;
            let dataset_name = find_data_dataset(&members)
                .ok_or("No valid dataset found")?;
            
            let dataset = subgroup.dataset(&dataset_name)?;
            let data: Array3<f32> = dataset.read()?;
            
            write_csv(&data, OUTPUT_DIR, group_name, &dataset_name)?;
        }
    }
    
    Ok(())
}

fn get_group_names(file: &File) -> Result<Vec<String>, Box<dyn Error>> {
    Ok(file.member_names()?)
}

fn find_data_dataset(names: &[String]) -> Option<String> {
    names.iter().find(|n| *n != "Timestamps").cloned()
}

fn write_csv(
    data: &Array3<f32>,
    output_path: &str,
    group_name: &str,
    _dataset_name: &str,  // prefix with _ to silence warning
) -> Result<(), Box<dyn Error>> {
    let temperature_csv_path: String = format!("{}/{}_temperature.csv", output_path, group_name);
    let humidity_csv_path = format!("{}/{}_humidity.csv", output_path, group_name);
    
    let mut writer_t = Writer::from_path(&temperature_csv_path)?;
    let mut writer_h = Writer::from_path(&humidity_csv_path)?;
    
    let (_data_type, n_timestamps, n_fiber_points) = data.dim();
    
    let mut header = vec!["Timestamp".to_string()];
    for i in 0..n_fiber_points {
        header.push(format!("{} Meter", i));
    }
    
    writer_t.write_record(&header)?;
    writer_h.write_record(&header)?;
    
    for ts_idx in 0..n_timestamps {
        let mut row = vec![ts_idx.to_string()];
        for fiber_idx in 0..n_fiber_points {
            row.push(data[[0, ts_idx, fiber_idx]].to_string());
        }
        writer_t.write_record(&row)?;
    }
    
    for ts_idx in 0..n_timestamps {
        let mut row = vec![ts_idx.to_string()];
        for fiber_idx in 0..n_fiber_points {
            row.push(data[[1, ts_idx, fiber_idx]].to_string());
        }
        writer_h.write_record(&row)?;
    }
    
    writer_t.flush()?;
    writer_h.flush()?;
    
    println!("Created: {}", temperature_csv_path);
    println!("Created: {}", humidity_csv_path);
    
    Ok(())
}