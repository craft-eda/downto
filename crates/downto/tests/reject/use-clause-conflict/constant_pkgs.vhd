package uart_cfg is
  constant WIDTH  : positive := 8;
  constant STOP   : positive := 1;
end package uart_cfg;

package spi_cfg is
  constant WIDTH : positive := 16;
  constant CPOL  : bit := '0';
end package spi_cfg;
