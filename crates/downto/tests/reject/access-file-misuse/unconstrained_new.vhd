entity bitmap_alloc is
  generic (ROWS : positive := 4; COLS : positive := 16);
end entity bitmap_alloc;

architecture sim of bitmap_alloc is
  type row_ptr is access bit_vector;
  type row_table is array (0 to ROWS - 1) of row_ptr;
begin
  fill : process is
    variable table : row_table;
    variable ones  : natural := 0;
  begin
    for r in table'range loop
      table(r) := new bit_vector;
      for c in table(r)'range loop
        table(r)(c) := '1';
      end loop;
    end loop;
    for r in table'range loop
      for c in table(r)'range loop
        if table(r)(c) = '1' then
          ones := ones + 1;
        end if;
      end loop;
      deallocate(table(r));
    end loop;
    report "ones: " & integer'image(ones);
    wait;
  end process fill;
end architecture sim;
