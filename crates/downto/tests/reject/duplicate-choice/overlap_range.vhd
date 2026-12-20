entity thermal_zone is
  port (
    celsius : in  integer range -40 to 125;
    zone    : out natural range 0 to 3;
    alarm   : out bit
  );
end entity thermal_zone;

architecture rtl of thermal_zone is
begin
  classify : process (celsius) is
  begin
    alarm <= '0';
    case celsius is
      when -40 to -1 => zone <= 0;
      when 0 to 69   => zone <= 1;
      when 60 to 99  => zone <= 2;
      when 100 to 125 =>
        zone  <= 3;
        alarm <= '1';
    end case;
  end process classify;
end architecture rtl;

entity thermal_top is
end entity thermal_top;

architecture sim of thermal_top is
  signal t     : integer range -40 to 125 := 25;
  signal zone  : natural range 0 to 3;
  signal alarm : bit;
begin
  u : entity work.thermal_zone port map (celsius => t, zone => zone, alarm => alarm);
end architecture sim;
