use bonanca_defi::evm::aave::AaveV3;
use pyo3::{prelude::*, types::PyDict};

use crate::wallets::evm::{PyEvmWallet, parse_txn_receipt};

#[pyclass(name = "AaveV3")]
pub struct PyAaveV3 {
    pool: String,
}

#[pymethods]
impl PyAaveV3 {
    #[new]
    fn new(pool: &str) -> Self {
        Self { pool: pool.to_string() }
    }

    fn get_user_data<'py>(
        &self,
        py: Python<'py>,
        user: &str,
        wallet: &PyEvmWallet,
    ) -> PyResult<Py<PyDict>> {
        let aave = AaveV3::new(&self.pool, &wallet.inner)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
        let result = wallet
            .rt
            .block_on(aave.get_user_data(user))
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;

        let dict = PyDict::new(py);

        dict.set_item("Total Collateral", result.total_collateral)?;
        dict.set_item("Total Debt", result.total_debt)?;
        dict.set_item("Available Borrows", result.available_borrows)?;
        dict.set_item("Liquidation Threshold", result.liquidation_threshold)?;
        dict.set_item("Ltv", result.ltv)?;
        dict.set_item("Health Factor", result.health_factor)?;

        Ok(dict.into())
    }

    // fn get_reserve_data(&self, token: &str, wallet: &PyEvmWallet) -> PyResult<String> {
    //     let aave = AaveV3::new(&self.pool, &wallet.inner)?;
    //     let result = wallet
    //         .rt
    //         .block_on(aave.get_reserve_data(token))
    //         .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;

    //     Ok(serde_json::to_string(&result).unwrap())
    // }

    fn supply<'py>(
        &self,
        py: Python<'py>,
        wallet: &PyEvmWallet,
        token: &str,
        amount: f64,
    ) -> PyResult<Py<PyDict>> {
        let aave = AaveV3::new(&self.pool, &wallet.inner)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
        let receipt = wallet
            .rt
            .block_on(aave.supply(token, amount))
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;

        parse_txn_receipt(py, receipt)
    }

    fn borrow<'py>(
        &self,
        py: Python<'py>,
        wallet: &PyEvmWallet,
        token: &str,
        amount: f64,
    ) -> PyResult<Py<PyDict>> {
        let aave = AaveV3::new(&self.pool, &wallet.inner)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
        let receipt = wallet
            .rt
            .block_on(aave.borrow(token, amount))
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;

        parse_txn_receipt(py, receipt)
    }

    fn repay<'py>(
        &self,
        py: Python<'py>,
        wallet: &PyEvmWallet,
        token: &str,
        amount: f64,
    ) -> PyResult<Py<PyDict>> {
        let aave = AaveV3::new(&self.pool, &wallet.inner)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
        let receipt = wallet
            .rt
            .block_on(aave.repay(token, amount))
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;

        parse_txn_receipt(py, receipt)
    }

    fn withdraw<'py>(
        &self,
        py: Python<'py>,
        wallet: &PyEvmWallet,
        token: &str,
        amount: f64,
    ) -> PyResult<Py<PyDict>> {
        let aave = AaveV3::new(&self.pool, &wallet.inner)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
        let receipt = wallet
            .rt
            .block_on(aave.withdraw(token, amount))
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;

        parse_txn_receipt(py, receipt)
    }
}
