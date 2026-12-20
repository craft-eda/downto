library ieee;
use ieee.std_logic_1164.all;
use work.bus_pkg.all;

entity shared_bus is
  generic (
    MASTERS : positive range 2 to 16 := 4;
    WIDTH   : positive := 16
  );
  port (
    clk       : in  std_ulogic;
    requests  : in  std_ulogic_vector(MASTERS - 1 downto 0);
    addresses : in  word_array(0 to MASTERS - 1)(WIDTH - 1 downto 0);
    raise     : in  std_ulogic_vector(MASTERS - 1 downto 0);
    bus_addr  : out std_logic_vector(WIDTH - 1 downto 0);
    owner     : out integer;
    ack       : out std_logic;
    irq       : out std_ulogic_vector(MASTERS - 1 downto 0)
  );
end entity shared_bus;

architecture arbitrated of shared_bus is
  signal grant      : grant_t := -1;
  signal addr_bus   : std_logic_vector(WIDTH - 1 downto 0) bus;
  signal ack_line   : std_logic bus;
  signal owner_reg  : owner_t register;
  signal flags      : wired_flags(MASTERS - 1 downto 0);

  disconnect ack_line : std_logic after 1 ns;
  disconnect owner_reg : owner_t after 0 ns;
begin
  arbitrate : process (clk) is
  begin
    if rising_edge(clk) then
      grant <= next_grant(requests, grant);
    end if;
  end process arbitrate;

  master : for i in 0 to MASTERS - 1 generate
    drive : block (grant = i) is
    begin
      addr_bus  <= guarded std_logic_vector(addresses(i));
      ack_line  <= guarded '1';
      owner_reg <= guarded i;
    end block drive;

    interrupt : process (clk) is
      variable pending : std_ulogic := '0';
      variable mine    : std_ulogic_vector(MASTERS - 1 downto 0);
    begin
      if rising_edge(clk) then
        flags <= one_slot(i, MASTERS, raise(i));
        if flags'driving then
          mine    := flags'driving_value;
          pending := mine(i);
        end if;
      end if;
    end process interrupt;
  end generate master;

  idle : block (grant = -1) is
  begin
    addr_bus <= guarded (others => 'Z');
  end block idle;

  bus_addr <= addr_bus;
  owner    <= owner_reg;
  ack      <= reject 1 ns inertial ack_line after 2 ns;
  irq      <= transport flags after 3 ns;
end architecture arbitrated;
