entity link_walker is
end entity link_walker;

architecture sim of link_walker is
  type hop;
  type hop_ptr is access hop;
  type hop is record
    node : natural;
    next_hop : hop_ptr;
  end record;
begin
  walk : process is
    variable route : hop_ptr;
    variable hops  : natural;
  begin
    route := new hop'(node => 3, next_hop => new hop'(node => 9, next_hop => null));
    hops := null;
    while route /= null loop
      hops := hops + 1;
      route := route.next_hop;
    end loop;
    assert hops = 2 report "route broken" severity failure;
    wait;
  end process walk;
end architecture sim;
