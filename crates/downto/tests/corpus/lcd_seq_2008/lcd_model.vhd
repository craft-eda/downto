-- Character LCD bus model: checks the enable pulse, data stability and
-- execution times, and keeps display RAM so that the text can be checked.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

library lcd_lib;
use lcd_lib.lcd_pkg.all;

entity lcd_model is
  generic (
    T_SETUP : time := 60 ns;
    T_PULSE : time := 250 ns;
    T_SHORT : time := 1 us;
    T_LONG  : time := 4 us);
  port (
    lcd_rs   : in  std_ulogic;
    lcd_e    : in  std_ulogic;
    lcd_data : in  byte_t;
    line1    : out string(1 to 40);
    line2    : out string(1 to 40);
    shown    : out boolean;
    writes   : out natural;
    commands : out natural);
end entity lcd_model;

architecture behaviour of lcd_model is
begin
  bus_check : process is
    type ddram_t is array (0 to 127) of character;
    variable ram       : ddram_t := (others => ' ');
    variable addr      : natural range 0 to 127 := 0;
    variable rose      : time    := 0 ns;
    variable last_fall : time    := 0 ns;
    variable busy_for  : time    := 0 ns;
    variable first     : boolean := true;
    variable n_cmd     : natural := 0;
    variable n_wr      : natural := 0;
    variable on_flag   : boolean := false;
    variable b         : byte_t;

    -- Forty characters of display RAM from BASE, as a string indexed from 1.
    impure function row (base : natural) return string is
      variable s : string(1 to 40);
    begin
      for i in s'range loop
        s(i) := ram(base + i - 1);
      end loop;
      return s;
    end function row;
  begin
    wait until rising_edge(lcd_e);
    rose := now;
    assert now - last_fall >= busy_for
      report "enable raised " & time'image(now - last_fall) & " after the last operation, "
             & "which needs " & time'image(busy_for)
      severity failure;
    wait until falling_edge(lcd_e);
    assert now - rose >= T_PULSE
      report "enable pulse of " & time'image(now - rose) severity failure;
    assert lcd_data'stable(T_PULSE) and lcd_rs'stable(T_PULSE)
      report "bus changed while enable was high" severity failure;
    assert lcd_data'last_event >= T_PULSE + T_SETUP
      report "data set up only " & time'image(lcd_data'last_event - T_PULSE) & " ahead"
      severity failure;
    last_fall := now;
    b := lcd_data;
    if lcd_rs = '1' then
      ram(addr) := character'val(to_integer(unsigned(b)));
      addr      := (addr + 1) mod 128;
      n_wr      := n_wr + 1;
      busy_for  := T_SHORT;
    else
      n_cmd    := n_cmd + 1;
      busy_for := T_SHORT;
      if b = x"00" then
        report "invalid instruction" severity failure;
      elsif b(7) = '1' then
        addr := to_integer(unsigned(b(6 downto 0)));
      elsif b(6) = '1' then
        report "character generator RAM not modelled" severity failure;
      elsif b(5) = '1' then
        assert b(4 downto 2) = "110"
          report "function set " & to_hstring(b) severity failure;
        if first then
          busy_for := T_LONG;
          first    := false;
        end if;
      elsif b(4) = '1' then
        null;                             -- cursor or display shift
      elsif b(3) = '1' then
        on_flag := b(2) = '1';
      elsif b(2) = '1' then
        assert b(1) = '1' report "decrementing entry mode not modelled" severity failure;
      else
        -- Clear (bit 0) or return home (bit 1).
        if b(0) = '1' then
          ram := (others => ' ');
        end if;
        addr     := 0;
        busy_for := T_LONG;
      end if;
      assert classify(b) /= i_invalid report "classify disagrees" severity failure;
    end if;
    line1    <= row(0);
    line2    <= row(64);
    shown    <= on_flag;
    writes   <= n_wr;
    commands <= n_cmd;
  end process bus_check;
end architecture behaviour;
