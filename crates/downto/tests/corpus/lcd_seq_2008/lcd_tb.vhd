-- Runs the LCD controller against the bus model and checks the text shown.
library ieee;
use ieee.std_logic_1164.all;

library lcd_lib;
use lcd_lib.lcd_pkg.all;

entity lcd_tb is
  generic (
    CLK_NS  : positive := 10;
    VARIANT : natural  := 0);
end entity lcd_tb;

architecture sim of lcd_tb is
  constant PERIOD  : time := CLK_NS * 1 ns;
  constant T_SETUP : time := 60 ns;
  constant T_PULSE : time := 250 ns;
  constant T_POWER : time := 15 us;
  constant T_SHORT : time := 1 us;
  constant T_LONG  : time := 4 us;

  subtype text_t is string(1 to 16);

  type texts_t is array (0 to 2, 1 to 2) of text_t;

  constant TEXTS : texts_t := (
    0 => (1 => "downto          ", 2 => "vhdl-2008 corpus"),
    1 => ("line one        ", "  second line   "),
    2 => (others => (1 => '>', others => ' ')));

  -- The text without trailing spaces.
  function trimmed (s : string) return string is
  begin
    for i in s'reverse_range loop
      if s(i) /= ' ' then
        return s(s'low to i);
      end if;
    end loop;
    return "";
  end function trimmed;

  constant LINE1 : string := trimmed(TEXTS(VARIANT, 1));
  constant LINE2 : string := trimmed(TEXTS(VARIANT, 2));

  signal clk      : std_ulogic := '0';
  signal rst      : std_ulogic := '1';
  signal lcd_rs   : std_ulogic;
  signal lcd_e    : std_ulogic;
  signal lcd_data : byte_t;
  signal clears   : natural;
  signal done     : std_ulogic;
  signal shown1   : string(1 to 40);
  signal shown2   : string(1 to 40);
  signal is_on    : boolean;
  signal writes   : natural;
  signal commands : natural;
  signal stop     : boolean    := false;
begin
  clk <= not clk after PERIOD / 2 when not stop;

  dut : entity lcd_lib.lcd_ctrl
    generic map (
      CLK_PERIOD => PERIOD, T_SETUP => T_SETUP, T_PULSE => T_PULSE,
      T_POWER => T_POWER, T_SHORT => T_SHORT, T_LONG => T_LONG,
      LINE1 => LINE1, LINE2 => LINE2)
    port map (
      clk => clk, rst => rst, lcd_rs => lcd_rs, lcd_e => lcd_e, lcd_data => lcd_data,
      clears => clears, done => done);

  model : entity work.lcd_model
    generic map (T_SETUP => T_SETUP, T_PULSE => T_PULSE, T_SHORT => T_SHORT, T_LONG => T_LONG)
    port map (
      lcd_rs => lcd_rs, lcd_e => lcd_e, lcd_data => lcd_data, line1 => shown1,
      line2 => shown2, shown => is_on, writes => writes, commands => commands);

  check : process is
    variable expect1 : string(1 to 40) := (others => ' ');
    variable expect2 : string(1 to 40) := (others => ' ');
  begin
    wait for 3 * PERIOD;
    rst <= '0';
    wait until done = '1' for 10 ms;
    assert done = '1' report "controller never finished" severity failure;
    expect1(1 to LINE1'length) := LINE1;
    expect2(1 to LINE2'length) := LINE2;
    assert shown1 = expect1 report "line 1 shows """ & shown1 & """" severity failure;
    assert shown2 = expect2 report "line 2 shows """ & shown2 & """" severity failure;
    assert is_on report "display left off" severity failure;
    assert clears = 1 report natural'image(clears) & " clears" severity failure;
    assert writes = LINE1'length + LINE2'length
      report natural'image(writes) & " characters written" severity failure;
    assert commands = 8 report natural'image(commands) & " instructions" severity failure;
    report "lines """ & LINE1 & """ and """ & LINE2 & """ shown at " & time'image(now);
    report "lcd_seq_2008: PASS";
    stop <= true;
    std.env.finish;
  end process check;
end architecture sim;
