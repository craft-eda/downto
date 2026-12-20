library ieee;
use ieee.std_logic_1164.all;
use work.wired_pkg.all;

-- A peripheral that raises one shared interrupt line until acknowledged.
entity irq_source is
  generic (LINE : natural);
  port (
    clk  : in  std_ulogic;
    fire : in  std_ulogic;
    ack  : in  std_ulogic;
    irq  : out irq_vector
  );
end entity irq_source;

architecture rtl of irq_source is
begin
  drive : process (clk) is
    variable pending : boolean := false;
    variable driven  : std_ulogic_vector(irq'range);
  begin
    if rising_edge(clk) then
      if ?? ack then
        pending := false;
      elsif ?? fire then
        pending := true;
      end if;
      for i in irq'range loop
        if i = LINE and pending then
          irq(i) <= '1';
        else
          irq(i) <= 'Z';
        end if;
      end loop;
      if irq'driving then
        driven := irq'driving_value;
        assert driven(LINE) /= '0'
          report "open-drain source drove a low level" severity error;
      end if;
    end if;
  end process drive;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use work.wired_pkg.all;

entity wired_irq_ctrl is
  generic (SOURCES : positive := 6);
  port (
    clk     : in  std_ulogic;
    fire    : in  std_ulogic_vector(0 to SOURCES - 1);
    ack     : in  std_ulogic_vector(0 to SOURCES - 1);
    claim   : in  std_ulogic_vector(0 to SOURCES - 1);
    vector  : out natural range 0 to 4;
    owner   : out integer;
    busy    : out bit;
    pending : out std_ulogic_vector(3 downto 0)
  );
end entity wired_irq_ctrl;

architecture rtl of wired_irq_ctrl is
  constant LINES : positive := 4;
  signal irq          : irq_vector(LINES - 1 downto 0);
  signal irq_delayed  : std_ulogic_vector(LINES - 1 downto 0);
  signal irq_filtered : std_ulogic_vector(LINES - 1 downto 0);
  signal busy_line    : wand_bit bus;
  signal last_owner   : owner_id register;
  signal sampled      : std_ulogic_vector(LINES - 1 downto 0);
  disconnect busy_line : wand_bit after 1 ns;
  disconnect last_owner : owner_id after 2 ns;
begin
  src : for s in 0 to SOURCES - 1 generate
    u_src : entity work.irq_source
      generic map (LINE => s mod LINES)
      port map (clk => clk, fire => fire(s), ack => ack(s), irq => irq);

    arbitration : block (claim(s) = '1') is
    begin
      busy_line  <= guarded '0';
      last_owner <= guarded s after 1 ns;
    end block arbitration;
  end generate src;

  -- Board trace delay, then a glitch filter on the controller input.
  irq_delayed  <= transport pulled_down(std_ulogic_vector(irq)) after 3 ns;
  irq_filtered <= reject 2 ns inertial irq_delayed after 4 ns;

  with irq_filtered select? vector <=
    4 when "1---",
    3 when "01--",
    2 when "001-",
    1 when "0001",
    0 when others;

  -- Samples the settled value of each time step; a postponed process must not
  -- schedule a delta cycle.
  latch : postponed process (irq_filtered) is
  begin
    sampled <= irq_filtered after 1 ns;
  end process latch;

  pending <= sampled;
  busy    <= busy_line;
  owner   <= last_owner;
end architecture rtl;
