package masking_pkg is
  function nibble_ones(word : bit_vector(7 downto 0)) return natural;
end package masking_pkg;

package body masking_pkg is
  function masked (
    data : bit_vector;
    mask : bit_vector(data'length - 1 downto 0)
  ) return natural is
    alias bits : bit_vector(data'length - 1 downto 0) is data;
    alias keep : bit_vector(mask'length - 1 downto 0) is mask;
    variable count : natural := 0;
  begin
    for i in bits'range loop
      if (bits(i) and keep(i)) = '1' then
        count := count + 1;
      end if;
    end loop;
    return count;
  end function;

  function nibble_ones(word : bit_vector(7 downto 0)) return natural is
  begin
    return masked(word, x"0f");
  end function;
end package body masking_pkg;
