package grid_pkg is
  type bit_grid is array (natural range <>, natural range <>) of bit;
  type bit_list is array (natural range <>) of bit;
  function or_grid(drivers : bit_grid) return bit;
  function or_list(drivers : bit_list) return bit;
  subtype or_bit is or_grid bit;
end package grid_pkg;

package body grid_pkg is
  function or_grid(drivers : bit_grid) return bit is
  begin
    for i in drivers'range(1) loop
      for j in drivers'range(2) loop
        if drivers(i, j) = '1' then
          return '1';
        end if;
      end loop;
    end loop;
    return '0';
  end function;

  function or_list(drivers : bit_list) return bit is
  begin
    for i in drivers'range loop
      if drivers(i) = '1' then
        return '1';
      end if;
    end loop;
    return '0';
  end function;
end package body grid_pkg;
