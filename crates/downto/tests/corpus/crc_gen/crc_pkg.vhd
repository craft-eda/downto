library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package crc_pkg is
  type bit_matrix is array (natural range <>, natural range <>) of std_ulogic;

  constant CRC32_POLY : std_ulogic_vector(31 downto 0) := x"04C11DB7";
  constant CRC16_POLY : std_ulogic_vector(15 downto 0) := x"1021";
  constant CRC8_POLY  : std_ulogic_vector(7 downto 0)  := x"07";

  function reflect(v : std_ulogic_vector) return std_ulogic_vector;
  function crc_update(crc, data, poly : std_ulogic_vector) return std_ulogic_vector;
  function transition_matrix(poly : std_ulogic_vector; data_width : positive) return bit_matrix;
  function matrix_row(m : bit_matrix; row : natural) return std_ulogic_vector;
  function check_value(poly, init, xorout : std_ulogic_vector; reflected : boolean)
    return std_ulogic_vector;
  function verify(poly, init, xorout : std_ulogic_vector; reflected : boolean;
                  expected : std_ulogic_vector) return boolean;
end package crc_pkg;

package body crc_pkg is
  function reflect(v : std_ulogic_vector) return std_ulogic_vector is
    variable r : std_ulogic_vector(v'range);
  begin
    for i in v'range loop
      r(v'left + v'right - i) := v(i);
    end loop;
    return r;
  end function reflect;

  -- Most significant data bit first; polynomial without the implicit x**n term.
  function crc_update(crc, data, poly : std_ulogic_vector) return std_ulogic_vector is
    alias p : std_ulogic_vector(poly'length - 1 downto 0) is poly;
    alias d : std_ulogic_vector(data'length - 1 downto 0) is data;
    variable c : std_ulogic_vector(poly'length - 1 downto 0) := crc;
    variable feedback : std_ulogic;
  begin
    for i in d'range loop
      feedback := c(c'high) xor d(i);
      c := c(c'high - 1 downto 0) & '0';
      if feedback = '1' then
        c := c xor p;
      end if;
    end loop;
    return c;
  end function crc_update;

  -- Column j < n is the response to state bit j, column n + k to data bit k.
  function transition_matrix(poly : std_ulogic_vector; data_width : positive) return bit_matrix is
    constant N : positive := poly'length;
    constant ZERO_DATA  : std_ulogic_vector(data_width - 1 downto 0) := (others => '0');
    constant ZERO_STATE : std_ulogic_vector(N - 1 downto 0) := (others => '0');
    variable m : bit_matrix(0 to N - 1, 0 to N + data_width - 1);
    variable unit_s : std_ulogic_vector(N - 1 downto 0);
    variable unit_d : std_ulogic_vector(data_width - 1 downto 0);
    variable column : std_ulogic_vector(N - 1 downto 0);
  begin
    for j in 0 to N + data_width - 1 loop
      unit_s := ZERO_STATE;
      unit_d := ZERO_DATA;
      if j < N then
        unit_s(j) := '1';
      else
        unit_d(j - N) := '1';
      end if;
      column := crc_update(unit_s, unit_d, poly);
      for i in 0 to N - 1 loop
        m(i, j) := column(i);
      end loop;
    end loop;
    return m;
  end function transition_matrix;

  function matrix_row(m : bit_matrix; row : natural) return std_ulogic_vector is
    variable r : std_ulogic_vector(m'length(2) - 1 downto 0);
  begin
    for j in m'range(2) loop
      r(j - m'low(2)) := m(row, j);
    end loop;
    return r;
  end function matrix_row;

  function check_value(poly, init, xorout : std_ulogic_vector; reflected : boolean)
    return std_ulogic_vector is
    constant MESSAGE : string := "123456789";
    variable crc  : std_ulogic_vector(poly'length - 1 downto 0) := init;
    variable byte : std_ulogic_vector(7 downto 0);
  begin
    for c in MESSAGE'range loop
      byte := std_ulogic_vector(to_unsigned(character'pos(MESSAGE(c)), 8));
      if reflected then
        byte := reflect(byte);
      end if;
      crc := crc_update(crc, byte, poly);
    end loop;
    if reflected then
      crc := reflect(crc);
    end if;
    return crc xor xorout;
  end function check_value;

  function verify(poly, init, xorout : std_ulogic_vector; reflected : boolean;
                  expected : std_ulogic_vector) return boolean is
    constant GOT : std_ulogic_vector(poly'length - 1 downto 0) :=
      check_value(poly, init, xorout, reflected);
  begin
    assert GOT = expected
      report "CRC check value " & to_hstring(GOT) & " expected " & to_hstring(expected)
      severity failure;
    return GOT = expected;
  end function verify;
end package body crc_pkg;
