library ieee;
use ieee.std_logic_1164.all;

entity retry_ctrl is
  generic (MAX_TRIES : positive := 3);
  port (
    clk    : in  std_ulogic;
    fail   : in  std_ulogic;
    give_up : out std_ulogic
  );
end entity retry_ctrl;

architecture rtl of retry_ctrl is
begin
  retry : block is
    signal tries : natural range 0 to MAX_TRIES := 0;
  begin
    count : process (clk) is
    begin
      if rising_edge(clk) then
        for i in 1 to 1 loop
          if fail = '0' then
            exit retry;
          end if;
          if tries < MAX_TRIES then
            tries <= tries + 1;
          end if;
        end loop;
      end if;
    end process count;
    give_up <= '1' when tries = MAX_TRIES else '0';
  end block retry;
end architecture rtl;
