library ieee;
use ieee.std_logic_1164.all;

entity link_trainer is
  generic (
    START_MODE : natural := 4;
    RETRIES    : positive := 3
  );
  port (
    clk    : in  std_ulogic;
    locked : in  std_ulogic;
    speed  : out std_ulogic_vector(1 downto 0);
    failed : out std_ulogic
  );
end entity link_trainer;

architecture rtl of link_trainer is
  type speed_t is (GEN1, GEN2, GEN3, GEN4);
  constant FIRST : speed_t := speed_t'val(START_MODE);
  signal current : speed_t := FIRST;
  signal tries   : natural range 0 to RETRIES := 0;
begin
  train : process (clk) is
  begin
    if rising_edge(clk) then
      if locked = '0' then
        if tries = RETRIES then
          if current = GEN1 then
            failed <= '1';
          else
            current <= speed_t'pred(current);
            tries   <= 0;
          end if;
        else
          tries <= tries + 1;
        end if;
      end if;
    end if;
  end process train;
  speed <= std_ulogic_vector'("00") when current = GEN1 else "01" when current = GEN2
           else "10" when current = GEN3 else "11";
end architecture rtl;
