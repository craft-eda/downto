-- A bus shared by AGENTS agents through resolved signals, with a slot
-- counter that gives each agent one turn in AGENTS + 1 cycles.
library work;
use work.res_pkg.all;

entity shared_bus is
  generic (
    AGENTS     : positive := 5;
    LANES      : positive := 4;
    ROGUE_ID   : natural  := natural'high;
    ROGUE_SLOT : natural  := natural'high
  );
  port (
    clk        : in  bit;
    bus_req    : out request_t;
    bus_ready  : out bit;
    bus_lanes  : out wire_vector(0 to LANES - 1);
    bus_status : out status_t;
    slot_out   : out natural
  );
end entity shared_bus;

architecture structure of shared_bus is
  signal req    : rrequest;
  signal ready  : rwire;
  signal lane_bus : rlanes(0 to LANES - 1);
  signal status : rstatus;
  signal slot   : natural := 0;
begin
  slots : process (clk) is
  begin
    if clk'event and clk = '1' then
      if slot = AGENTS then
        slot <= 0;
      else
        slot <= slot + 1;
      end if;
    end if;
  end process slots;

  agent_gen : for i in 0 to AGENTS - 1 generate
    constant MISBEHAVES : boolean := i = ROGUE_ID;
  begin
    honest : if not MISBEHAVES generate
      agent : entity work.bus_agent
        generic map (ID => i, LANES => LANES)
        port map (clk => clk, slot => slot, req => req, ready => ready, lane_out => lane_bus,
                  status => status, seen => req);
    else generate
      agent : entity work.bus_agent
        generic map (ID => i, LANES => LANES, ROGUE_SLOT => ROGUE_SLOT)
        port map (clk => clk, slot => slot, req => req, ready => ready, lane_out => lane_bus,
                  status => status, seen => req);
    end generate honest;
  end generate agent_gen;

  bus_req    <= req;
  bus_ready  <= sense(ready);
  bus_status <= status;
  slot_out   <= slot;

  lane_copy : for l in 0 to LANES - 1 generate
    bus_lanes(l) <= lane_bus(l);
  end generate lane_copy;
end architecture structure;
