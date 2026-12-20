library ieee;
use ieee.std_logic_1164.all;

entity parity_gen is
  generic (WIDTH : positive := 32);
  port (
    clk    : in  std_ulogic;
    d      : in  std_ulogic_vector(WIDTH - 1 downto 0);
    parity : out std_ulogic
  );
end entity parity_gen;

architecture rtl of parity_gen is
  signal last_bit : std_ulogic;

  function even_parity(d : std_ulogic_vector) return std_ulogic is
    variable result : std_ulogic := '0';
  begin
    for i in d'range loop
      last_bit <= d(i);
    end loop;
    return result;
  end function;
begin
  parity <= even_parity(d) when rising_edge(clk);
end architecture rtl;
