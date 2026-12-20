library ieee;
use ieee.std_logic_1164.all;

entity scan_chain_tb is
  generic (CELLS : positive := 6);
end entity scan_chain_tb;

architecture sim of scan_chain_tb is
  signal chain : std_ulogic_vector(0 to CELLS - 1) := (others => '0');
begin
  shift : process is
  begin
    for cell in chain'range loop
      chain(cell) <= '1';
      wait for 10 ns;
      cell <= force 0;
      wait for 5 ns;
      chain(cell) <= release;
    end loop;
    wait;
  end process shift;
end architecture sim;
