library ieee;
use ieee.std_logic_1164.all;

entity scoreboard is
  port (
    clk  : in std_ulogic;
    data : in std_ulogic_vector(7 downto 0)
  );
end entity scoreboard;

architecture behav of scoreboard is
  type tracker is protected
    procedure record_value(variable v : inout std_ulogic_vector);
  end protected tracker;

  type tracker is protected body
    variable last : std_ulogic_vector(7 downto 0) := (others => '0');
    procedure record_value(variable v : inout std_ulogic_vector) is
    begin
      last := v;
      v := not v;
    end procedure;
  end protected body tracker;

  shared variable board : tracker;
begin
  watch : process (clk) is
    variable seen : std_ulogic_vector(7 downto 0);
  begin
    if rising_edge(clk) then
      seen := data;
      board.record_value(data);
    end if;
  end process watch;
end architecture behav;
