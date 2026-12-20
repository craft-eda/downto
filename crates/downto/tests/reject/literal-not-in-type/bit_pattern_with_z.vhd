entity pattern_check is
  generic (WIDTH : positive := 4);
  port (
    clk   : in  bit;
    din   : in  bit_vector(WIDTH - 1 downto 0);
    match : out bit
  );
end entity pattern_check;

architecture rtl of pattern_check is
  constant SYNC : bit_vector(3 downto 0) := "10Z1";
begin
  assert WIDTH = SYNC'length report "pattern width mismatch" severity failure;

  compare : process (clk) is
  begin
    if clk'event and clk = '1' then
      if din = SYNC then
        match <= '1';
      else
        match <= '0';
      end if;
    end if;
  end process compare;
end architecture rtl;
