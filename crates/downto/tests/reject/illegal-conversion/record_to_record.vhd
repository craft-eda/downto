package cfg_types is
  type uart_cfg_t is record
    baud   : positive;
    parity : boolean;
  end record;
  type spi_cfg_t is record
    baud   : positive;
    parity : boolean;
  end record;
end package cfg_types;

use work.cfg_types.all;

entity cfg_bridge is
  generic (BAUD : positive := 9600);
end entity cfg_bridge;

architecture rtl of cfg_bridge is
  constant UART_CFG : uart_cfg_t := (baud => BAUD, parity => true);
  constant SPI_CFG  : spi_cfg_t  := spi_cfg_t(UART_CFG);
begin
  assert SPI_CFG.baud = BAUD severity failure;
end architecture rtl;

-- Both peripherals share the reference oscillator; the SPI side reuses
-- the UART rate selection so that one register programs both.
