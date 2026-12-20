package wd_pkg is
  type wd_state is (DISARMED, ARMED, ALERT, TIMED_OUT);
  function warn_point(limit : positive) return natural;
end package wd_pkg;

package body wd_pkg is
  function warn_point(limit : positive) return natural is
  begin
    return limit - limit / 4;
  end function;
end package body wd_pkg;

library ieee;
use ieee.std_logic_1164.all;

entity prescaler is
  generic (DIVIDE : positive);
  port (
    clk, rst : in  std_ulogic;
    tick     : out std_ulogic
  );
end entity prescaler;

architecture rtl of prescaler is
  signal counter : natural range 0 to DIVIDE - 1 := 0;
begin
  count_down : process (clk) is
  begin
    if rising_edge(clk) then
      tick <= '0';
      if rst = '1' then
        counter <= 0;
      elsif counter = DIVIDE - 1 then
        counter <= 0;
        tick    <= '1';
      else
        counter <= counter + 1;
      end if;
    end if;
  end process count_down;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use work.wd_pkg.all;

entity watchdog is
  generic (
    TIMEOUT : positive := 20;
    DIVIDE  : positive := 4
  );
  port (
    clk, rst  : in  std_ulogic;
    arm, kick : in  std_ulogic;
    warning   : out std_ulogic;
    expired   : out std_ulogic
  );
end entity watchdog;

architecture rtl of watchdog is
  constant LIMIT : natural := TIMEOUT;
  constant WARN  : natural := warn_point(TIMEOUT);
  signal tick  : std_ulogic;
  signal count : natural := 0;
  signal state : wd_state := DISARMED;
begin
  pre : entity work.prescaler
    generic map (DIVIDE)
    port map (clk, rst, tick);

  supervise : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        state <= DISARMED;
        count <= 0;
      else
        case state is
          when DISARMED =>
            if arm = '1' then
              state <= ARMED;
              count <= 0;
            end if;
          when ARMED | ALERT =>
            if kick = '1' then
              state <= ARMED;
              count <= 0;
            elsif tick = '1' then
              count <= count + 1;
              if count + 1 >= LIMIT then
                state <= TIMED_OUT;
              elsif count + 1 >= WARN then
                state <= ALERT;
              end if;
            end if;
          when TIMED_OUT =>
            null;
        end case;
      end if;
    end if;
  end process supervise;

  warning <= '1' when state = ALERT else '0';
  expired <= '1' when state = TIMED_OUT else '0';
end architecture rtl;
