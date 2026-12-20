library ieee;
use ieee.std_logic_1164.all;

entity parity_gen is
  generic (WIDTH : positive := 32);
  port (
    clk    : in  std_ulogic;
    enable : in  std_ulogic;
    d      : in  std_ulogic_vector(WIDTH - 1 downto 0);
    parity : out std_ulogic
  );
end entity parity_gen;

architecture rtl of parity_gen is
  function even_parity(v : std_ulogic_vector) return std_ulogic is
    variable result : std_ulogic := '0';
  begin
    for i in v'range loop
      result := result xor (v(i) and enable);
    end loop;
    return result;
  end function;
begin
  parity <= even_parity(d) when rising_edge(clk) and enable = '1';
end architecture rtl;
