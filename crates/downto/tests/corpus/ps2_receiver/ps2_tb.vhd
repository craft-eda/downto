-- A keyboard model types a line of text, with shift, an arrow key and a
-- corrupted frame. The testbench rebuilds the text from key events.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library ps2_lib;
use ps2_lib.ps2_pkg.all;

entity ps2_tb is
  generic (
    HALF_BIT : time := 2 us;
    TEXT_IN  : string := "Hello World 42!"
  );
end entity ps2_tb;

architecture sim of ps2_tb is
  constant CLK_PERIOD : time := 100 ns;

  signal clk        : std_ulogic := '0';
  signal rst        : std_ulogic := '1';
  signal running    : boolean := true;
  signal ps2_clk    : std_logic := 'H';
  signal ps2_data   : std_logic := 'H';
  signal kb_clk     : std_ulogic := 'Z';
  signal kb_data    : std_ulogic := 'Z';
  signal code       : byte_t;
  signal code_valid : std_ulogic;
  signal rx_error   : std_ulogic;
  signal event      : key_event_t;
  signal ev_valid   : std_ulogic;
  signal shifted    : boolean;
  signal unknown    : natural;
  signal typed      : string(1 to 32) := (others => NUL);
  signal typed_len  : natural := 0;
  signal arrows     : natural := 0;
  signal errors     : natural := 0;

  function to_stdulogic(b : boolean) return std_ulogic is
  begin
    if b then
      return '1';
    end if;
    return '0';
  end function to_stdulogic;

  -- Device-side frame: start, eight data bits, odd parity, stop. Lines are
  -- open collector, so a one releases the line.
  procedure send_code(signal   clk_line  : out std_ulogic;
                      signal   data_line : out std_ulogic;
                      constant byte      : in  byte_t;
                      constant bad_parity: in  boolean := false) is
    variable frame : std_ulogic_vector(0 to 10);
  begin
    frame := '0' & byte(0) & byte(1) & byte(2) & byte(3) & byte(4) & byte(5) & byte(6)
             & byte(7) & (odd_parity(byte) xor to_stdulogic(bad_parity)) & '1';
    for i in frame'range loop
      data_line <= 'Z' when frame(i) = '1' else '0';
      wait for HALF_BIT / 2;
      clk_line <= '0';
      wait for HALF_BIT;
      clk_line <= 'Z';
      wait for HALF_BIT / 2;
    end loop;
    data_line <= 'Z';
    wait for 4 * HALF_BIT;
  end procedure send_code;

  type stroke_t is record
    key   : keycap_t;
    shift : boolean;
  end record stroke_t;

  function stroke_of(c : character) return stroke_t is
    constant SHIFTED_DIGITS : string(1 to 10) := ")!@#$%^&*(";
  begin
    case c is
      when 'a' to 'z' =>
        return (keycap_t'val(keycap_t'pos(KEY_A) + character'pos(c) - character'pos('a')), false);
      when 'A' to 'Z' =>
        return (keycap_t'val(keycap_t'pos(KEY_A) + character'pos(c) - character'pos('A')), true);
      when '0' to '9' =>
        return (keycap_t'val(keycap_t'pos(KEY_0) + character'pos(c) - character'pos('0')), false);
      when ' ' =>
        return (KEY_SPACE, false);
      when others =>
        for i in SHIFTED_DIGITS'range loop
          if SHIFTED_DIGITS(i) = c then
            return (key => keycap_t'val(keycap_t'pos(KEY_0) + i - 1), shift => true);
          end if;
        end loop;
        report "no key for '" & c & "'" severity failure;
        return (KEY_NONE, false);
    end case;
  end function stroke_of;
begin
  clk <= not clk after CLK_PERIOD / 2 when running;
  rst <= '0' after 5 * CLK_PERIOD;

  -- Pull-ups and the keyboard's open-collector drivers.
  ps2_clk  <= 'H';
  ps2_data <= 'H';
  ps2_clk  <= kb_clk;
  ps2_data <= kb_data;

  rx : entity ps2_lib.ps2_rx
    generic map (FILTER => 4, TIMEOUT => 200)
    port map (clk => clk, rst => rst, ps2_clk => ps2_clk, ps2_data => ps2_data,
              code => code, valid => code_valid, error => rx_error);

  decoder : entity ps2_lib.ps2_decoder
    port map (clk => clk, rst => rst, code => code, code_valid => code_valid,
              event => event, ev_valid => ev_valid, shifted => shifted, unknown => unknown);

  keyboard : process is
    variable stroke : stroke_t;

    procedure tap(constant key : in keycap_t) is
    begin
      if is_extended(key) then
        send_code(kb_clk, kb_data, PREFIX_EXTENDED);
      end if;
      send_code(kb_clk, kb_data, SCAN_CODE(key));
      if is_extended(key) then
        send_code(kb_clk, kb_data, PREFIX_EXTENDED);
      end if;
      send_code(kb_clk, kb_data, PREFIX_BREAK);
      send_code(kb_clk, kb_data, SCAN_CODE(key));
    end procedure tap;
  begin
    wait until rst = '0';
    wait for 10 * HALF_BIT;
    for i in TEXT_IN'range loop
      stroke := stroke_of(TEXT_IN(i));
      if stroke.shift then
        send_code(kb_clk, kb_data, SCAN_CODE(KEY_LSHIFT));
      end if;
      tap(stroke.key);
      if stroke.shift then
        send_code(kb_clk, kb_data, PREFIX_BREAK);
        send_code(kb_clk, kb_data, SCAN_CODE(KEY_LSHIFT));
      end if;
      if i = TEXT_IN'left + 2 then
        tap(KEY_LEFT);
        tap(KEY_RIGHT);
        -- A frame with a parity error is dropped by the receiver.
        send_code(kb_clk, kb_data, SCAN_CODE(KEY_Q), bad_parity => true);
        -- A code outside the table, pressed and released.
        send_code(kb_clk, kb_data, x"0E");
        send_code(kb_clk, kb_data, PREFIX_BREAK);
        send_code(kb_clk, kb_data, x"0E");
      end if;
    end loop;
    tap(KEY_ENTER);
    wait;
  end process keyboard;

  console : process (clk) is
    variable c : character;
  begin
    if rising_edge(clk) then
      if rx_error = '1' then
        errors <= errors + 1;
      end if;
      if ev_valid = '1' and event.make then
        if event.key >= arrow_t'low and event.key <= arrow_t'high then
          assert event.extended report "arrow key without E0 prefix" severity failure;
          arrows <= arrows + 1;
        else
          c := to_char(event.key, shifted);
          if c /= NUL then
            typed(typed_len + 1) <= c;
            typed_len <= typed_len + 1;
          end if;
        end if;
      end if;
    end if;
  end process console;

  checker : process is
  begin
    wait until typed_len > 0 and typed(typed_len) = LF for 5 ms;
    assert typed_len = TEXT_IN'length + 1
      report "typed " & integer'image(typed_len) & " characters" severity failure;
    assert typed(1 to TEXT_IN'length) = TEXT_IN
      report "typed """ & typed(1 to TEXT_IN'length) & """" severity failure;
    assert arrows = 2 report integer'image(arrows) & " arrow presses" severity failure;
    assert errors = 1 report integer'image(errors) & " frame errors" severity failure;
    assert unknown = 2 report integer'image(unknown) & " unknown codes" severity failure;
    assert not shifted report "shift still held" severity failure;
    report "ps2_receiver: PASS";
    running <= false;
    std.env.finish;
  end process checker;
end architecture sim;
