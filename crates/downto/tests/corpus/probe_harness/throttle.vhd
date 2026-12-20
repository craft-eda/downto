context throttle_ctx is
  library ieee;
  use ieee.std_logic_1164.all;
  use ieee.numeric_std.all;
end context throttle_ctx;

context work.throttle_ctx;

package throttle_pkg is
  type level_t is (FULL, \3/4\, HALF, QUARTER, HALTED);
  type duty_table_t is array (level_t) of unsigned(7 downto 0);

  constant DUTY : duty_table_t := (
    FULL     => 8x"FF",
    \3/4\    => 8d"191",
    HALF     => 8x"80",
    QUARTER  => 8o"100",
    HALTED   => 8b"0"
  );

  signal global_enable : std_ulogic := '1';

  type event_counter is protected
    procedure count(level : level_t);
    impure function total(level : level_t) return natural;
  end protected event_counter;

  function step_down(l : level_t) return level_t;
  function step_up(l : level_t) return level_t;
end package throttle_pkg;

package body throttle_pkg is
  type event_counter is protected body
    type counts_t is array (level_t) of natural;
    variable counts : counts_t := (others => 0);

    procedure count(level : level_t) is
    begin
      counts(level) := counts(level) + 1;
    end procedure;

    impure function total(level : level_t) return natural is
    begin
      return counts(level);
    end function;
  end protected body event_counter;

  function step_down(l : level_t) return level_t is
  begin
    if l = level_t'high then
      return l;
    end if;
    return level_t'succ(l);
  end function;

  function step_up(l : level_t) return level_t is
  begin
    if l = level_t'low then
      return l;
    end if;
    return level_t'pred(l);
  end function;
end package body throttle_pkg;

context work.throttle_ctx;
use work.throttle_pkg.all;

-- Steps the clock duty cycle down while the die is hot and back up when cool.
entity throttle is
  generic (
    HOT_CODE  : unsigned(9 downto 0) := 10d"700";
    COOL_CODE : unsigned(9 downto 0) := 10d"600";
    DWELL     : positive := 8
  );
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    temp     : in  unsigned(9 downto 0);
    override : in  std_ulogic_vector(1 downto 0);
    duty_out : out unsigned(7 downto 0);
    pwm      : out std_ulogic
  );
end entity throttle;

architecture rtl of throttle is
  constant LEVELS : positive := level_t'pos(level_t'high) + 1;
  subtype dwell_t is natural range 0 to DWELL;

  shared variable stats : event_counter;

  signal level   : level_t := FULL;
  signal dwell_c : natural := 0;
  signal phase   : unsigned(7 downto 0) := (others => '0');
  signal target  : level_t;
begin
  assert DUTY(level_t'low)'length = duty_table_t'element'length
    report "duty table element width" severity failure;

  with override select?
    target <= HALTED   when "1-",
              QUARTER  when "01",
              level    when others;

  control : process (clk) is
    variable proposed : level'subtype;
  begin
    if rising_edge(clk) then
      if ?? rst then
        level   <= FULL;
        dwell_c <= 0;
      elsif dwell_c /= 0 then
        dwell_c <= dwell_c - 1;
      elsif temp >= HOT_CODE then
        proposed := step_down(level);
        level    <= proposed;
        dwell_c  <= DWELL;
        stats.count(proposed);
      elsif temp < COOL_CODE then
        level   <= step_up(level);
        dwell_c <= DWELL;
      end if;
      phase <= phase + 1;
    end if;
  end process control;

  duty_out <= DUTY(target);
  pwm      <= global_enable and (phase ?< DUTY(target));

  assert LEVELS = 5 and dwell_t'base'high >= DWELL;
end architecture rtl;
