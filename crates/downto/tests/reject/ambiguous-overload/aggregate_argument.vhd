library ieee;
use ieee.std_logic_1164.all;

entity spi_stim is
end entity spi_stim;

architecture sim of spi_stim is
  signal mosi : std_ulogic := '0';
  signal sclk : std_ulogic := '0';

  procedure send(constant bits : in bit_vector; signal sdo, clk : out std_ulogic) is
  begin
    for i in bits'range loop
      sdo <= to_stdulogic(bits(i));
      clk <= '0', '1' after 5 ns;
      wait for 10 ns;
    end loop;
  end procedure;

  procedure send(constant bits : in std_ulogic_vector; signal sdo, clk : out std_ulogic) is
  begin
    send(to_bitvector(bits), sdo, clk);
  end procedure;
begin
  stim : process is
  begin
    send(('1', '0', '1', '1'), mosi, sclk);
    wait;
  end process stim;
end architecture sim;
