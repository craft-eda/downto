-- One manager, N subordinates. One transaction is in flight at a time;
-- writes and reads take turns when both are pending. Addresses that match
-- no region are answered locally with DECERR.
library ieee;
use ieee.std_logic_1164.all;
library axil_lib;
use axil_lib.axil_pkg.all;

entity axil_interconnect is
  generic (
    REGIONS : address_map_t
  );
  port (
    clk     : in  std_ulogic;
    rst     : in  std_ulogic;
    m_in    : in  m2s_t;
    m_out   : out s2m_t;
    s_out   : out m2s_array_t(REGIONS'range);
    s_in    : in  s2m_array_t(REGIONS'range);
    errors  : out natural
  );
end entity axil_interconnect;

architecture rtl of axil_interconnect is
  type state_t is (IDLE, WRITE_FWD, WRITE_ERR, WRITE_ERR_RESP, READ_FWD, READ_ERR, READ_ERR_RESP);
  signal state      : state_t := IDLE;
  signal sel        : natural range REGIONS'range := REGIONS'low;
  signal prefer_rd  : boolean := false;
  signal n_errors   : natural := 0;
begin
  errors <= n_errors;

  sequencer : process (clk) is
    variable target : integer;
  begin
    if rising_edge(clk) then
      if rst = '1' then
        state     <= IDLE;
        prefer_rd <= false;
        n_errors  <= 0;
      else
        case state is
          when IDLE =>
            if m_in.awvalid = '1' and m_in.wvalid = '1' and not (prefer_rd and m_in.arvalid = '1') then
              target    := decode(m_in.awaddr, REGIONS);
              prefer_rd <= true;
              if target < 0 then
                state <= WRITE_ERR;
              else
                sel   <= target;
                state <= WRITE_FWD;
              end if;
            elsif m_in.arvalid = '1' then
              target    := decode(m_in.araddr, REGIONS);
              prefer_rd <= false;
              if target < 0 then
                state <= READ_ERR;
              else
                sel   <= target;
                state <= READ_FWD;
              end if;
            end if;
          when WRITE_FWD =>
            if s_in(sel).bvalid = '1' and m_in.bready = '1' then
              state <= IDLE;
            end if;
          when WRITE_ERR =>
            state <= WRITE_ERR_RESP;
          when WRITE_ERR_RESP =>
            if m_in.bready = '1' then
              n_errors <= n_errors + 1;
              state    <= IDLE;
            end if;
          when READ_FWD =>
            if s_in(sel).rvalid = '1' and m_in.rready = '1' then
              state <= IDLE;
            end if;
          when READ_ERR =>
            state <= READ_ERR_RESP;
          when READ_ERR_RESP =>
            if m_in.rready = '1' then
              n_errors <= n_errors + 1;
              state    <= IDLE;
            end if;
        end case;
      end if;
    end if;
  end process sequencer;

  route : process (all) is
  begin
    s_out <= (others => M2S_IDLE);
    m_out <= S2M_IDLE;
    case state is
      when WRITE_FWD =>
        s_out(sel).awaddr  <= m_in.awaddr;
        s_out(sel).awvalid <= m_in.awvalid;
        s_out(sel).wdata   <= m_in.wdata;
        s_out(sel).wstrb   <= m_in.wstrb;
        s_out(sel).wvalid  <= m_in.wvalid;
        s_out(sel).bready  <= m_in.bready;
        m_out.awready <= s_in(sel).awready;
        m_out.wready  <= s_in(sel).wready;
        m_out.bvalid  <= s_in(sel).bvalid;
        m_out.bresp   <= s_in(sel).bresp;
      when WRITE_ERR =>
        m_out.awready <= '1';
        m_out.wready  <= '1';
      when WRITE_ERR_RESP =>
        m_out.bvalid <= '1';
        m_out.bresp  <= RESP_DECERR;
      when READ_FWD =>
        s_out(sel).araddr  <= m_in.araddr;
        s_out(sel).arvalid <= m_in.arvalid;
        s_out(sel).rready  <= m_in.rready;
        m_out.arready <= s_in(sel).arready;
        m_out.rvalid  <= s_in(sel).rvalid;
        m_out.rdata   <= s_in(sel).rdata;
        m_out.rresp   <= s_in(sel).rresp;
      when READ_ERR =>
        m_out.arready <= '1';
      when READ_ERR_RESP =>
        m_out.rvalid <= '1';
        m_out.rdata  <= x"DEC0DEAD";
        m_out.rresp  <= RESP_DECERR;
      when IDLE =>
        null;
    end case;
  end process route;
end architecture rtl;
