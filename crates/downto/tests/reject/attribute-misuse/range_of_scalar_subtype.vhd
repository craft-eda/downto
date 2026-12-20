entity count_scan is
end entity count_scan;

architecture sim of count_scan is
  subtype count_t is integer range 0 to 7;
  signal total : natural := 0;
begin
  process is
    variable acc : natural := 0;
  begin
    for i in count_t'range loop
      acc := acc + i;
    end loop;
    total <= acc;
    wait;
  end process;

  check : process is
  begin
    wait for 1 ns;
    assert total = 28 report "sum of the count range is wrong" severity error;
    wait;
  end process check;
end architecture sim;
