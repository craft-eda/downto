library ieee;
use ieee.std_logic_1164.all;

entity prescaler_chain is
  generic (STAGES : positive := 40);
  port (clk : in std_ulogic; slow : out std_ulogic);
end entity prescaler_chain;

architecture rtl of prescaler_chain is
  function total_division(stages : positive) return positive is
    variable product : positive := 1;
  begin
    for s in 1 to stages loop
      product := product * 2;
    end loop;
    return product;
  end function;
  constant DIVISION : positive := total_division(STAGES);
  signal count : natural range 0 to DIVISION - 1 := 0;
begin
  count <= (count + 1) mod DIVISION when rising_edge(clk);
  slow  <= '1' when count < DIVISION / 2 else '0';
end architecture rtl;
