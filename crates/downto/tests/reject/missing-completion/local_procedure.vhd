library ieee;
use ieee.std_logic_1164.all;

entity reg_writer is
  port (
    clk   : in  std_ulogic;
    start : in  std_ulogic;
    addr  : out std_ulogic_vector(7 downto 0);
    data  : out std_ulogic_vector(7 downto 0);
    we    : out std_ulogic
  );
end entity reg_writer;

architecture rtl of reg_writer is
  procedure clear_bus(signal a, d : out std_ulogic_vector; signal w : out std_ulogic);
begin
  process (clk) is
    variable step : natural range 0 to 3 := 0;
  begin
    if rising_edge(clk) then
      clear_bus(addr, data, we);
      if start = '1' or step /= 0 then
        addr <= x"10";
        step := (step + 1) mod 4;
      end if;
    end if;
  end process;
end architecture rtl;
