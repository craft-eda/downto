-- One agent of the time-multiplexed bus. In its own slot it drives a
-- request, its lane and the shared ready wire; otherwise it drives the
-- idle values that the resolution functions ignore.
library work;
use work.res_pkg.all;

entity bus_agent is
  generic (
    ID    : natural;
    LANES : positive := 4;
    -- In this slot the agent misbehaves and drives a request outside its
    -- turn; natural'high disables it.
    ROGUE_SLOT : natural := natural'high
  );
  port (
    clk    : in  bit;
    slot   : in  natural;
    req    : out rrequest := NO_REQUEST;
    ready  : out rwire    := FLOAT;
    lane_out : out rlanes(0 to LANES - 1) := (others => FLOAT);
    status : out rstatus  := (busy => false, errors => 0);
    -- Value the agent last saw on the bus, for checking.
    seen   : in  rrequest
  );
end entity bus_agent;

architecture behaviour of bus_agent is
  signal sent   : natural := 0;
  signal errors : natural := 0;
begin
  drive : process (clk) is
    variable mine : boolean;
  begin
    if clk'event and clk = '1' then
      mine := slot = ID or slot = ROGUE_SLOT;
      if mine then
        req   <= (valid => true, owner => ID, addr => (ID * 16 + sent) mod 256,
                  data => ID * 1000 + sent);
        ready <= LOW;
        lane_out <= (others => FLOAT);
        lane_out(ID mod LANES) <= HIGH;
        sent  <= sent + 1;
      else
        req   <= NO_REQUEST;
        ready <= FLOAT;
        lane_out <= (others => FLOAT);
      end if;
      status <= (busy => mine, errors => errors);
    end if;
  end process drive;

  -- Count bus values that are neither idle nor a clean request.
  observe : process (clk) is
  begin
    if clk'event and clk = '0' then
      if seen = COLLISION then
        errors <= errors + 1;
      end if;
    end if;
  end process observe;
end architecture behaviour;
