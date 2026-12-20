entity gain_table is
  port (
    sel  : in  natural range 0 to 7;
    gain : out integer
  );
end entity gain_table;

architecture rtl of gain_table is
begin
  lookup : process (sel) is
  begin
    case sel is
      when 0      => gain <= 1;
      when 1      => gain <= 2;
      when 2      => gain <= 4;
      when 3      => gain <= 8;
      when 4 | 5  => gain <= 16;
      when 6      => gain <= 32;
    end case;
  end process lookup;
end architecture rtl;

entity gain_top is
end entity gain_top;

architecture sim of gain_top is
  signal sel  : natural range 0 to 7 := 0;
  signal gain : integer;
begin
  u : entity work.gain_table port map (sel => sel, gain => gain);
end architecture sim;
