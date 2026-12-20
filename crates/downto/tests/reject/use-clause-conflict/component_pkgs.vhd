package std_cells is
  component sync_cell is
    port (clk, d : in bit; q : out bit);
  end component sync_cell;
end package std_cells;

package lowpower_cells is
  component sync_cell is
    port (clk, d, en : in bit; q : out bit);
  end component sync_cell;
end package lowpower_cells;

entity sync_cell is
  port (clk, d : in bit; q : out bit);
end entity sync_cell;

architecture rtl of sync_cell is
  signal meta : bit := '0';
begin
  process (clk) is
  begin
    if clk'event and clk = '1' then
      meta <= d;
      q <= meta;
    end if;
  end process;
end architecture rtl;
