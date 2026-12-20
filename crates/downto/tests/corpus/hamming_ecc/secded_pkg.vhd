library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

-- Extended Hamming code: position 0 holds overall parity, powers of two hold
-- check bits, and every other position of 1 to N holds a data bit.
package secded_pkg is
  type mask_array is array (natural range <>) of std_ulogic_vector;
  type status_t is (clean, corrected, uncorrectable);

  function check_bits(data_width : positive) return positive;
  function code_width(data_width : positive) return positive;
  function is_power_of_two(n : natural) return boolean;
  function parity_masks(data_width : positive) return mask_array;
  function scatter(data : std_ulogic_vector; n : positive) return std_ulogic_vector;
  function gather(code : std_ulogic_vector; data_width : positive) return std_ulogic_vector;
  function encode(data : std_ulogic_vector) return std_ulogic_vector;
end package secded_pkg;

package body secded_pkg is
  function check_bits(data_width : positive) return positive is
    variable r : positive := 1;
  begin
    while 2 ** r < data_width + r + 1 loop
      r := r + 1;
    end loop;
    return r;
  end function check_bits;

  function code_width(data_width : positive) return positive is
  begin
    return data_width + check_bits(data_width) + 1;
  end function code_width;

  function is_power_of_two(n : natural) return boolean is
    variable v : natural := n;
  begin
    if v = 0 then
      return false;
    end if;
    while v mod 2 = 0 loop
      v := v / 2;
    end loop;
    return v = 1;
  end function is_power_of_two;

  function parity_masks(data_width : positive) return mask_array is
    constant R : positive := check_bits(data_width);
    constant N : positive := data_width + R;
    variable masks : mask_array(0 to R - 1)(0 to N) := (others => (others => '0'));
  begin
    for p in masks'range loop
      for pos in 1 to N loop
        if (pos / 2 ** p) mod 2 = 1 then
          masks(p)(pos) := '1';
        end if;
      end loop;
    end loop;
    return masks;
  end function parity_masks;

  function scatter(data : std_ulogic_vector; n : positive) return std_ulogic_vector is
    alias d : std_ulogic_vector(0 to data'length - 1) is data;
    variable code : std_ulogic_vector(0 to n) := (others => '0');
    variable next_bit : natural := 0;
  begin
    for pos in 1 to n loop
      if not is_power_of_two(pos) then
        code(pos) := d(next_bit);
        next_bit := next_bit + 1;
      end if;
    end loop;
    return code;
  end function scatter;

  function gather(code : std_ulogic_vector; data_width : positive) return std_ulogic_vector is
    alias c : std_ulogic_vector(0 to code'length - 1) is code;
    variable data : std_ulogic_vector(0 to data_width - 1);
    variable next_bit : natural := 0;
  begin
    for pos in 1 to c'high loop
      next when is_power_of_two(pos);
      data(next_bit) := c(pos);
      next_bit := next_bit + 1;
    end loop;
    return data;
  end function gather;

  function encode(data : std_ulogic_vector) return std_ulogic_vector is
    constant R : positive := check_bits(data'length);
    constant MASKS : mask_array := parity_masks(data'length);
    variable code : std_ulogic_vector(0 to data'length + R) := scatter(data, data'length + R);
  begin
    for p in 0 to R - 1 loop
      code(2 ** p) := xor (code and MASKS(p));
    end loop;
    code(0) := xor code;
    return code;
  end function encode;
end package body secded_pkg;
