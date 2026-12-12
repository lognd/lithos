Q43202 dma_buffer_region_not_dma
buf is in sram1; bdma (serving lpuart1.rxd) reaches only sram4; place it there: #[place(sram4)]
fix: write the accepted form stated in quartzite 19.2

Status: current. Stub: the trigger is a fact of the target part or board profile (DMA-capable regions, cacheability and stream element layouts), and no profile fixture states it (conformance/quartzite/DEFECTS.md item 2).
