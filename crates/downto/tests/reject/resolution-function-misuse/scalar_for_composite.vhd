library ieee;
use ieee.std_logic_1164.all;

entity shared_data_bus is
  port (
    oe_cpu, oe_dma : in  std_ulogic;
    cpu_d, dma_d   : in  std_ulogic_vector(7 downto 0);
    bus_d          : out std_ulogic_vector(7 downto 0)
  );
end entity shared_data_bus;

architecture rtl of shared_data_bus is
  subtype byte_bus is resolved std_ulogic_vector(7 downto 0);
  signal d : byte_bus;
begin
  d <= cpu_d when oe_cpu = '1' else (others => 'Z');
  d <= dma_d when oe_dma = '1' else (others => 'Z');
  bus_d <= d;

  contention : process (d) is
  begin
    if is_x(d) then
      report "bus contention" severity warning;
    end if;
  end process contention;
end architecture rtl;
