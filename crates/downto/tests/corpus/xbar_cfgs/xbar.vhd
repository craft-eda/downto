library xbar_ctx;
context xbar_ctx.xbar_context;

entity xbar is
  generic (
    INPUTS   : positive := 4;
    OUTPUTS  : positive := 4;
    DEPTH    : natural := 4;
    ARB_NAME : string := "round_robin"
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    in_valid  : in  std_ulogic_vector(INPUTS - 1 downto 0);
    in_flits  : in  flit_array(0 to INPUTS - 1);
    in_ready  : out std_ulogic_vector(INPUTS - 1 downto 0);
    out_ready : in  std_ulogic_vector(OUTPUTS - 1 downto 0);
    out_valid : out std_ulogic_vector(OUTPUTS - 1 downto 0);
    out_flits : out flit_array(0 to OUTPUTS - 1)
  );
end entity xbar;

architecture structural of xbar is
  constant ARB_KIND : arb_kind_t := arb_kind_t'value(ARB_NAME);

  component req_arbiter_c is
    generic (N : positive; NAME : string);
    port (
      clk   : in  std_ulogic;
      rst   : in  std_ulogic;
      req   : in  std_ulogic_vector(N - 1 downto 0);
      grant : out std_ulogic_vector(N - 1 downto 0)
    );
  end component req_arbiter_c;

  component out_queue is
    generic (DEPTH : natural);
    port (
      clk       : in  std_ulogic;
      rst       : in  std_ulogic;
      in_valid  : in  std_ulogic;
      in_flit   : in  flit_t;
      out_ready : in  std_ulogic;
      out_valid : out std_ulogic;
      out_flit  : out flit_t;
      full      : out std_ulogic
    );
  end component out_queue;

  type grant_matrix is array (natural range <>) of std_ulogic_vector(INPUTS - 1 downto 0);
  signal \grant-matrix\ : grant_matrix(0 to OUTPUTS - 1);
  signal \queue.full\   : std_ulogic_vector(OUTPUTS - 1 downto 0);
  signal maint_grant    : std_ulogic_vector(0 downto 0);
begin
  assert OUTPUTS - 1 <= port_id'high and INPUTS - 1 <= port_id'high
    report xbar'path_name & ": too many outputs" severity failure;

  -- Maintenance-port arbiter; production configurations leave it unbound.
  spare : component req_arbiter_c
    generic map (N => 1, NAME => "maintenance")
    port map (clk => clk, rst => '1', req => "0", grant => maint_grant);

  out_port : for o in 0 to OUTPUTS - 1 generate
    signal requests : std_ulogic_vector(INPUTS - 1 downto 0);
    signal winner   : flit_t;
    signal push     : std_ulogic;
  begin
    collect : process (all) is
    begin
      for i in requests'range loop
        requests(i) <= in_valid(i) and not \grant-matrix\(o)(i) and not \queue.full\(o)
                       when in_flits(i).dest = o else '0';
      end loop;
    end process collect;

    arb : case ARB_KIND generate
      when rr : round_robin =>
        for u : req_arbiter_c use entity work.req_arbiter(rotating);
      begin
        u : component req_arbiter_c
          generic map (N => INPUTS, NAME => "rr" & integer'image(o))
          port map (clk => clk, rst => rst, req => requests, grant => \grant-matrix\(o));
      when fp : fixed_priority =>
        for u : req_arbiter_c use entity work.req_arbiter(fixed);
      begin
        u : component req_arbiter_c
          generic map (N => INPUTS, NAME => "fp" & integer'image(o))
          port map (clk => clk, rst => rst, req => requests, grant => \grant-matrix\(o));
    end generate arb;

    select_flit : process (all) is
      variable pick : in_flits(0)'subtype;
    begin
      pick := in_flits(onehot_index(\grant-matrix\(o)));
      winner <= pick;
      push <= or \grant-matrix\(o);
    end process select_flit;

    q : component out_queue
      generic map (DEPTH => DEPTH)
      port map (
        clk => clk, rst => rst, in_valid => push, in_flit => winner,
        out_ready => out_ready(o), out_valid => out_valid(o), out_flit => out_flits(o),
        full => \queue.full\(o)
      );
  end generate out_port;

  ready : process (all) is
    variable any : std_ulogic_vector(INPUTS - 1 downto 0);
  begin
    any := (others => '0');
    for o in \grant-matrix\'range loop
      any := any or \grant-matrix\(o);
    end loop;
    in_ready <= any;
  end process ready;
end architecture structural;
