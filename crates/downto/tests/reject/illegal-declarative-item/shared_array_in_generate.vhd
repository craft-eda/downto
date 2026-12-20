library ieee;
use ieee.std_logic_1164.all;

entity port_counters is
  generic (PORTS : positive := 4);
  port (
    clk    : in  std_ulogic;
    hit    : in  std_ulogic_vector(PORTS - 1 downto 0);
    busy   : out std_ulogic_vector(PORTS - 1 downto 0)
  );
end entity port_counters;

architecture rtl of port_counters is
  type count_array is array (0 to 3) of natural;
begin
  per_port : for p in 0 to PORTS - 1 generate
    shared variable tallies : count_array;
    signal active : std_ulogic := '0';
  begin
    process (clk) is
    begin
      if rising_edge(clk) then
        active <= hit(p);
      end if;
    end process;
    busy(p) <= active;
  end generate per_port;
end architecture rtl;
