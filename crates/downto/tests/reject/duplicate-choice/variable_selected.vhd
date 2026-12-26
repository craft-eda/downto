entity gain_table is
  port (
    step : in  natural range 0 to 7;
    gain : out natural
  );
end entity;

architecture rtl of gain_table is
begin
  look_up : process (step)
    variable g : natural;
  begin
    with step select
      g := 1 when 0 to 3,
           2 when 3 to 5,
           4 when others;
    gain <= g;
  end process;
end architecture;

entity gain_table_top is
end entity;

architecture sim of gain_table_top is
  signal step : natural range 0 to 7 := 0;
  signal gain : natural;
begin
  dut : entity work.gain_table port map (step => step, gain => gain);
end architecture;
