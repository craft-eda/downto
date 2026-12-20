-- PS/2 keyboard scan code set 2: a key enumeration, the code tables in both
-- directions and the translation of key events to characters.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package ps2_pkg is
  subtype byte_t is std_ulogic_vector(7 downto 0);

  type keycap_t is (
    KEY_NONE,
    KEY_A, KEY_B, KEY_C, KEY_D, KEY_E, KEY_F, KEY_G, KEY_H, KEY_I, KEY_J, KEY_K, KEY_L, KEY_M,
    KEY_N, KEY_O, KEY_P, KEY_Q, KEY_R, KEY_S, KEY_T, KEY_U, KEY_V, KEY_W, KEY_X, KEY_Y, KEY_Z,
    KEY_0, KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6, KEY_7, KEY_8, KEY_9,
    KEY_SPACE, KEY_ENTER, KEY_BACKSPACE, KEY_LSHIFT, KEY_RSHIFT,
    KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT);

  subtype letter_t is keycap_t range KEY_A to KEY_Z;
  subtype digit_t is keycap_t range KEY_0 to KEY_9;
  subtype arrow_t is keycap_t range KEY_UP to KEY_RIGHT;

  constant PREFIX_EXTENDED : byte_t := x"E0";
  constant PREFIX_BREAK    : byte_t := x"F0";

  type key_event_t is record
    key      : keycap_t;
    make     : boolean;  -- false for a release
    extended : boolean;
  end record key_event_t;

  constant NO_EVENT : key_event_t := (key => KEY_NONE, make => false, extended => false);

  type code_table_t is array (keycap_t) of byte_t;
  constant SCAN_CODE : code_table_t := (
    KEY_A => x"1C", KEY_B => x"32", KEY_C => x"21", KEY_D => x"23", KEY_E => x"24",
    KEY_F => x"2B", KEY_G => x"34", KEY_H => x"33", KEY_I => x"43", KEY_J => x"3B",
    KEY_K => x"42", KEY_L => x"4B", KEY_M => x"3A", KEY_N => x"31", KEY_O => x"44",
    KEY_P => x"4D", KEY_Q => x"15", KEY_R => x"2D", KEY_S => x"1B", KEY_T => x"2C",
    KEY_U => x"3C", KEY_V => x"2A", KEY_W => x"1D", KEY_X => x"22", KEY_Y => x"35",
    KEY_Z => x"1A",
    KEY_0 => x"45", KEY_1 => x"16", KEY_2 => x"1E", KEY_3 => x"26", KEY_4 => x"25",
    KEY_5 => x"2E", KEY_6 => x"36", KEY_7 => x"3D", KEY_8 => x"3E", KEY_9 => x"46",
    KEY_SPACE => x"29", KEY_ENTER => x"5A", KEY_BACKSPACE => x"66",
    KEY_LSHIFT => x"12", KEY_RSHIFT => x"59",
    KEY_UP => x"75", KEY_DOWN => x"72", KEY_LEFT => x"6B", KEY_RIGHT => x"74",
    KEY_NONE => x"00");

  function is_extended(key : keycap_t) return boolean;
  function lookup(code : byte_t; extended : boolean) return keycap_t;
  function odd_parity(byte : byte_t) return std_ulogic;
  function to_char(key : keycap_t; shifted : boolean) return character;
end package ps2_pkg;

package body ps2_pkg is
  function is_extended(key : keycap_t) return boolean is
  begin
    return key >= arrow_t'low and key <= arrow_t'high;
  end function is_extended;

  function lookup(code : byte_t; extended : boolean) return keycap_t is
  begin
    for key in keycap_t'succ(KEY_NONE) to keycap_t'high loop
      if SCAN_CODE(key) = code and is_extended(key) = extended then
        return key;
      end if;
    end loop;
    return KEY_NONE;
  end function lookup;

  function odd_parity(byte : byte_t) return std_ulogic is
  begin
    return not (xor byte);
  end function odd_parity;

  function to_char(key : keycap_t; shifted : boolean) return character is
    constant SHIFTED_DIGITS : string(1 to 10) := ")!@#$%^&*(";
    variable offset : natural;
  begin
    if key >= letter_t'low and key <= letter_t'high then
      offset := keycap_t'pos(key) - keycap_t'pos(letter_t'low);
      if shifted then
        return character'val(character'pos('A') + offset);
      end if;
      return character'val(character'pos('a') + offset);
    elsif key >= digit_t'low and key <= digit_t'high then
      offset := keycap_t'pos(key) - keycap_t'pos(digit_t'low);
      if shifted then
        return SHIFTED_DIGITS(offset + 1);
      end if;
      return character'val(character'pos('0') + offset);
    end if;
    case key is
      when KEY_SPACE     => return ' ';
      when KEY_ENTER     => return LF;
      when KEY_BACKSPACE => return BS;
      when others        => return NUL;
    end case;
  end function to_char;
end package body ps2_pkg;
