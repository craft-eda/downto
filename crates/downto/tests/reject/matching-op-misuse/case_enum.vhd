library ieee;
use ieee.std_logic_1164.all;

entity link_fsm is
  port (
    clk, rst : in  std_ulogic;
    sync_ok  : in  std_ulogic;
    up       : out std_ulogic
  );
end entity link_fsm;

architecture rtl of link_fsm is
  type state_t is (DOWN, TRAINING, ACTIVE);
  signal state : state_t := DOWN;
begin
  next_state : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        state <= DOWN;
      else
        case state is
          when DOWN => state <= TRAINING;
          when TRAINING => state <= ACTIVE when sync_ok = '1' else TRAINING;
          when ACTIVE => state <= ACTIVE when sync_ok = '1' else DOWN;
        end case;
      end if;
    end if;
  end process next_state;

  with state select? up <=
    '1' when ACTIVE,
    '0' when others;
end architecture rtl;
