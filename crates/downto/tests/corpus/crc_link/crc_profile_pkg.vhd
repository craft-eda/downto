library ieee;
use ieee.numeric_bit.all;

package crc_profile_pkg is
  generic (
    WIDTH   : positive   := 16;
    POLY    : bit_vector(WIDTH - 1 downto 0) := (12 | 5 | 0 => '1', others => '0');
    INIT    : bit_vector(WIDTH - 1 downto 0) := (others => '1');
    XOR_OUT : bit_vector(WIDTH - 1 downto 0) := (others => '0');
    REFLECT : boolean    := false
  );

  subtype crc_t is bit_vector(WIDTH - 1 downto 0);

  constant POLY_N : crc_t;
  constant INIT_N : crc_t;

  function step(crc : crc_t; data : bit_vector) return crc_t;
  function finish(crc : crc_t) return crc_t;
  function of_string(s : string) return crc_t;
end package crc_profile_pkg;

package body crc_profile_pkg is
  constant POLY_N : crc_t := POLY;
  constant INIT_N : crc_t := INIT;

  function reverse(v : bit_vector) return bit_vector is
    variable r : bit_vector(v'range);
  begin
    for i in v'range loop
      r(i) := v(v'left + v'right - i);
    end loop;
    return r;
  end function;

  function step(crc : crc_t; data : bit_vector) return crc_t is
    variable c : crc_t := crc;
    alias d : bit_vector(data'length - 1 downto 0) is data;
    variable bits : bit_vector(d'range);
  begin
    if REFLECT then
      bits := reverse(d);
    else
      bits := d;
    end if;
    for i in bits'high downto 0 loop
      if (c(WIDTH - 1) xor bits(i)) = '1' then
        c := (c sll 1) xor POLY_N;
      else
        c := c sll 1;
      end if;
    end loop;
    return c;
  end function step;

  function finish(crc : crc_t) return crc_t is
  begin
    if REFLECT then
      return reverse(crc) xor XOR_OUT;
    end if;
    return crc xor XOR_OUT;
  end function;

  function of_string(s : string) return crc_t is
    variable c : crc_t := INIT_N;
    variable byte : bit_vector(7 downto 0);
  begin
    for i in s'range loop
      byte := bit_vector(to_unsigned(character'pos(s(i)), 8));
      c := step(c, byte);
    end loop;
    return finish(c);
  end function of_string;
end package body crc_profile_pkg;
