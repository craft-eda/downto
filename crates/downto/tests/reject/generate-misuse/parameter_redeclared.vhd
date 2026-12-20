library ieee;
use ieee.std_logic_1164.all;

entity tap_delay is
  generic (TAPS : positive := 4);
  port (
    clk  : in  std_ulogic;
    din  : in  std_ulogic;
    tapped : out std_ulogic_vector(TAPS - 1 downto 0)
  );
end entity tap_delay;

architecture rtl of tap_delay is
  signal line_q : std_ulogic_vector(TAPS downto 0) := (others => '0');
begin
  line_q(0) <= din;
  delay : for t in 0 to TAPS - 1 generate
    signal t : std_ulogic := '0';
  begin
    stage : process (clk) is
    begin
      if rising_edge(clk) then
        line_q(t + 1) <= line_q(t);
      end if;
    end process stage;
    tapped(t) <= line_q(t + 1);
  end generate delay;
end architecture rtl;
