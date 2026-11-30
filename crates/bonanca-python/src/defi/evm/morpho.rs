use bonanca_defi::evm::morpho::MorphoVaultV1;
use pyo3::{prelude::*, types::PyDict};

use crate::wallets::evm::{PyEvmWallet, parse_txn_receipt};

#[pyclass(name = "MorphoVaultV1")]
pub struct PyMorphoVaultV1 {
    vault: String,
}

#[pymethods]
impl PyMorphoVaultV1 {
    #[new]
    fn new(vault: &str) -> Self {
        Self { vault: vault.to_string() }
    }

    fn supply<'py>(
        &self,
        py: Python<'py>,
        wallet: &PyEvmWallet,
        amount: f64,
    ) -> PyResult<Py<PyDict>> {
        let morpho = MorphoVaultV1::new(&self.vault, &wallet.inner)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
        let receipt = wallet
            .rt
            .block_on(morpho.supply(amount))
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;

        parse_txn_receipt(py, receipt)
    }

    fn withdraw<'py>(
        &self,
        py: Python<'py>,
        wallet: &PyEvmWallet,
        amount: f64,
    ) -> PyResult<Py<PyDict>> {
        let morpho = MorphoVaultV1::new(&self.vault, &wallet.inner)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
        let receipt = wallet
            .rt
            .block_on(morpho.withdraw(amount))
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;

        parse_txn_receipt(py, receipt)
    }
}
