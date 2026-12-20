library ieee;
use ieee.std_logic_1164.all;

entity tap_select is
  generic (TAPS : positive := 6);
  port (
    clk  : in  std_ulogic;
    din  : in  std_ulogic_vector(TAPS - 1 downto 0);
    dout : out std_ulogic_vector(TAPS - 1 downto 0)
  );
end entity tap_select;

architecture rtl of tap_select is
  procedure wrap(variable idx : inout natural; limit : positive) is
  begin
    if idx >= limit then
      idx := idx - limit;
    end if;
  end procedure;
begin
  tap_gen : for t in 0 to TAPS - 1 generate
    sample : process (clk) is
      variable src : natural := t + 1;
    begin
      if rising_edge(clk) then
        wrap(t, TAPS);
        dout(t) <= din(src mod TAPS);
      end if;
    end process sample;
  end generate tap_gen;
end architecture rtl;
