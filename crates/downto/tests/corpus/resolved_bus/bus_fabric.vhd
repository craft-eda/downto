use work.wires_pkg.all;

entity bus_node is
  generic (
    ID    : natural;
    NODES : positive;
    WIDTH : positive := 8;
    SLOT  : time := 10 ns
  );
  port (
    data  : inout tri_bus(WIDTH - 1 downto 0);
    ack   : inout od_bit;
    flags : out sticky_flags;
    claim : out shared_claim
  );
end entity bus_node;

architecture behavioural of bus_node is
begin
  drive : process is
  begin
    data  <= idle_bus(WIDTH);
    ack   <= '1';
    flags <= (others => '0');
    claim <= NO_CLAIM;
    wait for ID * SLOT;

    data  <= pattern(ID, WIDTH);
    claim <= (busy => true, owner => ID, count => 1);
    flags(ID mod nibble'length) <= '1';
    wait for SLOT / 2;
    ack <= '0';
    wait for SLOT / 2;

    data  <= idle_bus(WIDTH);
    ack   <= '1';
    claim <= NO_CLAIM;
    wait for (NODES - ID) * SLOT;

    data(0) <= to_wire(bit'val(ID mod 2));
    claim   <= (busy => true, owner => ID, count => 1);
    wait;
  end process drive;
end architecture behavioural;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.wires_pkg.all;

entity bus_fabric_tb is
  generic (
    NODES : positive := 4;
    WIDTH : positive := 8
  );
end entity bus_fabric_tb;

architecture sim of bus_fabric_tb is
  constant SLOT : time := 10 ns;

  signal data  : tri_bus(WIDTH - 1 downto 0);
  signal ack   : od_bit;
  signal flags : sticky_flags;
  signal claim : shared_claim;

  signal select_id : natural := 0;
  signal wired     : std_logic_vector(3 downto 0);
begin
  attach : for i in 0 to NODES - 1 generate
    node : entity work.bus_node
      generic map (ID => i, NODES => NODES, WIDTH => WIDTH, SLOT => SLOT)
      port map (data, ack, flags, claim);

    std_driver : wired <= std_logic_vector(to_unsigned(i mod 16, 4)) when select_id = i else (others => 'Z');
  end generate attach;

  pull_down : wired <= (others => 'L');

  monitor : process is
  begin
    for i in 0 to NODES - 1 loop
      select_id <= i;
      wait for SLOT / 4;
      assert data = pattern(i, WIDTH) report "tristate value of node " & integer'image(i) severity error;
      assert ack = '1' severity error;
      assert claim.busy and claim.owner = i and claim.count = 1 severity error;
      assert to_integer(unsigned(to_x01(wired))) = i mod 16 severity error;
      wait for SLOT / 2;
      assert ack = '0' report "open-drain ack not pulled low" severity error;
      wait for SLOT / 4;
    end loop;
    select_id <= NODES;
    wait for SLOT / 4;
    assert data = idle_bus(WIDTH) report "bus not released" severity error;
    assert to_x01(wired) = "0000" report "pull-down not effective" severity error;
    assert flags = (flags'range => '1') or NODES < nibble'length severity error;
    wait for SLOT;
    if NODES > 1 then
      assert data(0) = 'X' report "contention not detected" severity error;
      assert claim.count = NODES and claim.owner = 0 severity error;
    end if;
    finish;
  end process monitor;
end architecture sim;
