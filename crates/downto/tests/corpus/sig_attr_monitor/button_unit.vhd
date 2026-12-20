-- A push-button front end: a counter debouncer followed by a one-hot
-- press classifier that tells short presses from long holds.
library ieee;
use ieee.std_logic_1164.all;

entity debounce is
  generic (STABLE_CYCLES : positive := 4);
  port (
    clk   : in  std_ulogic;
    raw   : in  std_ulogic;
    clean : out std_ulogic := '0'
  );
end entity debounce;

architecture rtl of debounce is
  signal sync    : std_ulogic_vector(1 downto 0) := "00";
  signal counter : natural range 0 to STABLE_CYCLES := 0;
  signal level   : std_ulogic := '0';
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      sync <= sync(0) & raw;
      if sync(1) = level then
        counter <= 0;
      elsif counter = STABLE_CYCLES - 1 then
        counter <= 0;
        level   <= sync(1);
      else
        counter <= counter + 1;
      end if;
    end if;
  end process;
  clean <= level;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity press_fsm is
  generic (HOLD_CYCLES : positive := 10);
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    button   : in  std_ulogic;
    -- One-hot: idle, pressed, held, released.
    state    : out std_ulogic_vector(3 downto 0);
    short_ev : out std_ulogic;
    long_ev  : out std_ulogic
  );
end entity press_fsm;

architecture rtl of press_fsm is
  constant S_IDLE     : std_ulogic_vector(3 downto 0) := "0001";
  constant S_PRESSED  : std_ulogic_vector(3 downto 0) := "0010";
  constant S_HELD     : std_ulogic_vector(3 downto 0) := "0100";
  constant S_RELEASED : std_ulogic_vector(3 downto 0) := "1000";

  signal current : std_ulogic_vector(3 downto 0) := S_IDLE;
  signal held    : natural range 0 to HOLD_CYCLES := 0;
  signal was_long : boolean := false;
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      short_ev <= '0';
      long_ev  <= '0';
      if rst = '1' then
        current <= S_IDLE;
        held    <= 0;
      else
        case current is
          when S_IDLE =>
            if button = '1' then
              current <= S_PRESSED;
              held    <= 0;
            end if;
          when S_PRESSED =>
            if button = '0' then
              current  <= S_RELEASED;
              was_long <= false;
            elsif held = HOLD_CYCLES - 1 then
              current <= S_HELD;
            else
              held <= held + 1;
            end if;
          when S_HELD =>
            if button = '0' then
              current  <= S_RELEASED;
              was_long <= true;
            end if;
          when S_RELEASED =>
            current <= S_IDLE;
            if was_long then
              long_ev <= '1';
            else
              short_ev <= '1';
            end if;
          when others =>
            current <= S_IDLE;
        end case;
      end if;
    end if;
  end process;
  state <= current;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity button_unit is
  generic (
    STABLE_CYCLES : positive := 4;
    HOLD_CYCLES   : positive := 10
  );
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    raw      : in  std_ulogic;
    clean    : out std_ulogic;
    state    : out std_ulogic_vector(3 downto 0);
    short_ev : out std_ulogic;
    long_ev  : out std_ulogic
  );
end entity button_unit;

architecture structure of button_unit is
  signal debounced : std_ulogic;
begin
  filter : entity work.debounce
    generic map (STABLE_CYCLES => STABLE_CYCLES)
    port map (clk => clk, raw => raw, clean => debounced);

  classify : entity work.press_fsm
    generic map (HOLD_CYCLES => HOLD_CYCLES)
    port map (clk => clk, rst => rst, button => debounced, state => state,
              short_ev => short_ev, long_ev => long_ev);

  clean <= debounced;
end architecture structure;
