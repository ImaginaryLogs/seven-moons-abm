# /// script
# requires-python = ">=3.11"
# dependencies = ["marimo", "matplotlib", "pandas", "networkx"]
# ///
"""Plots of the scenario bank. Make the data first:

    cargo run --release -- export

then, from the repository root:

    uvx marimo edit --sandbox analysis/dwarves.py
"""

import marimo

app = marimo.App(width="medium")


@app.cell
def _():
    from pathlib import Path

    import marimo as mo
    import matplotlib.pyplot as plt
    import networkx as nx
    import pandas as pd

    return Path, mo, nx, pd, plt


@app.cell
def _(Path, mo, pd):
    _data = Path(__file__).parent / "data"
    mo.stop(
        not (_data / "decisions.csv").exists(),
        mo.md("No data yet. Run `cargo run --release -- export` first."),
    )
    decisions = pd.read_csv(_data / "decisions.csv")
    signals = pd.read_csv(_data / "signals.csv")
    links = pd.read_csv(_data / "links.csv")
    truth = pd.read_csv(_data / "truth.csv")
    TYPES = {
        "Cooperative": "cooperative",
        "Opportunistic": "opportunistic",
        "ScarcityStressed": "scarcity_stressed",
    }
    return TYPES, decisions, links, signals, truth


@app.cell
def _(mo):
    mo.md("""
    ## Choices

    Share of decisions per action, with framing on. Scenarios whose dwarves are
    broke can only forage and rest.
    """)
    return


@app.cell
def _(decisions, plt):
    _on = decisions[(decisions.framing == 1) & decisions.alive]
    _share = (
        _on.groupby("scenario", sort=False).action.value_counts(normalize=True)
        .unstack(fill_value=0)
    )
    _ax = _share.plot.barh(stacked=True, figsize=(9, 7))
    _ax.invert_yaxis()
    _ax.set(xlabel="share of decisions", ylabel="")
    _ax.legend(loc="center left", bbox_to_anchor=(1, 0.5))
    plt.gcf()
    return


@app.cell
def _(decisions, mo):
    picked = mo.ui.dropdown(
        list(decisions.scenario.unique()), value="village", label="Scenario"
    )
    picked
    return (picked,)


@app.cell
def _(decisions, picked, plt):
    _rows = decisions[(decisions.scenario == picked.value) & decisions.alive]
    _needs = ["health", "satiety", "shelter", "belonging", "standing", "currency"]
    _fig, _axes = plt.subplots(1, 6, figsize=(18, 3), sharex=True)
    for _ax, _need in zip(_axes, _needs):
        for _on, _label in [(1, "framing"), (0, "no framing")]:
            _by = _rows[_rows.framing == _on].groupby("tick")[_need]
            _ax.plot(_by.mean(), label=_label)
        _ax.set(title=_need, xlabel="tick")
    _axes[0].legend()
    _fig.suptitle(f"{picked.value}: mean over living dwarves and seeds")
    _fig.tight_layout()
    _fig
    return


@app.cell
def _(mo):
    mo.md("""
    ## Bayesian information

    A hidden-type dwarf sends one signal per tick. The line is the probability the
    watcher gives the **true** type (mean over seeds, band from the 10th to the
    90th percentile). `Leave` ends the relationship, and nothing is learned after
    it, so compare framing on with off.
    """)
    return


@app.cell
def _(TYPES, pd, signals, truth):
    _scored = []
    for _case in truth.itertuples():
        _s = signals[
            (signals.scenario == _case.scenario)
            & (signals["from"] == _case.sender)
            & (signals.to == _case.observer)
        ].copy()
        _s["kind"] = _case.kind
        _s["p_true"] = _s[TYPES[_case.kind]]
        _s["brier"] = sum(
            (_s[_column] - (_name == _case.kind)) ** 2
            for _name, _column in TYPES.items()
        )
        _scored.append(_s)
    scored = pd.concat(_scored)
    return (scored,)


@app.cell
def _(TYPES, plt, scored):
    _fig, _axes = plt.subplots(1, 3, figsize=(14, 3.5), sharey=True)
    _alone = scored[scored.scenario.str.startswith("hidden-")]
    for _ax, _kind in zip(_axes, TYPES):
        for _on, _label in [(1, "framing"), (0, "no framing")]:
            _by = _alone[(_alone.kind == _kind) & (_alone.framing == _on)].groupby(
                "tick"
            )["p_true"]
            _line = _ax.plot(_by.mean(), label=_label)[0]
            _ax.fill_between(
                _by.mean().index,
                _by.quantile(0.1),
                _by.quantile(0.9),
                alpha=0.15,
                color=_line.get_color(),
            )
        _ax.axhline(1 / 3, linestyle=":", color="grey")
        _ax.set(title=f"truly {_kind}", xlabel="tick", ylim=(0, 1))
    _axes[0].set_ylabel("P(true type)")
    _axes[0].legend()
    _fig.tight_layout()
    _fig
    return


@app.cell
def _(TYPES, plt, scored):
    _fig, _ax = plt.subplots(figsize=(7, 3.5))
    for (_on, _kind), _rows in scored.groupby(["framing", "kind"]):
        _ax.plot(
            _rows.groupby("tick").brier.mean(),
            label=f"{_kind}, {'framing' if _on else 'no framing'}",
            color=f"C{list(TYPES).index(_kind)}",
            linestyle="-" if _on else "--",
        )
    _ax.axhline(2 / 3, linestyle=":", color="grey")
    _ax.set(
        xlabel="tick",
        ylabel="Brier score (lower is better)",
        title="Dotted: knowing nothing",
    )
    _ax.legend()
    _fig
    return


@app.cell
def _(mo):
    mo.md("""
    ## Relationship graph

    An arrow from A to B is how A sees B. Colour is the most common frame over
    seeds; width is mean trust.
    """)
    return


@app.cell
def _(links, mo):
    graphed = mo.ui.dropdown(
        list(links.scenario.unique()), value="two-camps", label="Scenario"
    )
    graphed
    return (graphed,)


@app.cell
def _(graphed, links, nx, plt):
    _colors = {
        "Unframed": "grey",
        "SocialNorm": "tab:green",
        "MonetaryNorm": "tab:orange",
        "DefensiveExit": "tab:red",
    }
    _rows = links[(links.scenario == graphed.value) & (links.framing == 1)]
    _graph = nx.DiGraph()
    for (_a, _b), _pair in _rows.groupby(["holder", "other"]):
        _graph.add_edge(
            _a, _b, frame=_pair.frame.mode()[0], trust=_pair.trust.mean()
        )
    _fig, _ax = plt.subplots(figsize=(6, 5))
    nx.draw_networkx(
        _graph,
        pos=nx.circular_layout(_graph),
        ax=_ax,
        node_color="lightgrey",
        node_size=600,
        connectionstyle="arc3,rad=0.12",
        edge_color=[_colors[d["frame"]] for *_, d in _graph.edges(data=True)],
        width=[1 + 4 * d["trust"] for *_, d in _graph.edges(data=True)],
    )
    for _frame, _color in _colors.items():
        _ax.plot([], [], color=_color, label=_frame)
    _ax.legend(fontsize=8)
    _ax.set_title(graphed.value)
    _ax.axis("off")
    _fig
    return


@app.cell
def _(mo):
    mo.md("""
    ## Trust over time
    """)
    return


@app.cell
def _(picked, plt, signals):
    _rows = signals[(signals.scenario == picked.value) & (signals.framing == 1)]
    _fig, _ax = plt.subplots(figsize=(8, 3.5))
    _ax.set_prop_cycle(color=plt.colormaps["tab20"].colors)
    for (_a, _b), _pair in _rows.groupby(["from", "to"]):
        _wide = _pair.pivot_table(index="tick", columns="seed", values="to_trust")
        _wide = _wide.reindex(range(int(signals.tick.max()) + 1)).ffill()
        _ax.plot(_wide.mean(axis=1), label=f"{_b} of {_a}")
    _ax.set(xlabel="tick", ylabel="trust", title=picked.value)
    if len(_rows):
        _ax.legend(fontsize=7, ncols=4)
    _fig
    return


@app.cell
def _(mo):
    mo.md("""
    ## Market and body

    Coins and unsold meals per dwarf, deals over time, and stress. Only scenarios
    with those rules switched on move here.
    """)
    return


@app.cell
def _(mo, pd, Path):
    _data = Path(__file__).parent / "data"
    bodies = pd.read_csv(_data / "bodies.csv")
    deals = pd.read_csv(_data / "deals.csv")
    bodied = mo.ui.dropdown(
        list(bodies.scenario.unique()), value="everything", label="Scenario"
    )
    bodied
    return bodied, bodies, deals


@app.cell
def _(bodied, bodies, deals, plt):
    _rows = bodies[(bodies.scenario == bodied.value) & (bodies.framing == 1)]
    _fig, _axes = plt.subplots(1, 4, figsize=(16, 3))
    for _ax, _column in zip(_axes, ["coins", "food", "stress"]):
        for _agent, _one in _rows.groupby("agent"):
            _ax.plot(_one.groupby("tick")[_column].mean(), label=f"dwarf {_agent}")
        _ax.set(title=_column, xlabel="tick")
    _sold = deals[(deals.scenario == bodied.value) & (deals.framing == 1)]
    _seeds = _rows.seed.nunique()
    for _good, _one in _sold.groupby("good"):
        _axes[3].plot(_one.groupby("tick").size().cumsum() / _seeds, label=_good)
    _axes[3].set(title="deals so far, per run", xlabel="tick")
    _axes[0].legend(fontsize=8)
    if len(_sold):
        _axes[3].legend(fontsize=8)
    _fig.suptitle(bodied.value)
    _fig.tight_layout()
    _fig
    return


@app.cell
def _(Path, bodies, pd, plt):
    _deaths = pd.read_csv(Path(__file__).parent / "data" / "deaths.csv")
    _fig, (_left, _right) = plt.subplots(1, 2, figsize=(14, 4))
    _on = bodies[bodies.framing == 1]
    _dying = _deaths[_deaths.framing == 1]
    for _name in _dying.scenario.unique():
        _one = _on[_on.scenario == _name]
        _left.plot(_one.groupby("tick").alive.mean(), label=_name)
    _left.set(title="share still alive", xlabel="tick", ylim=(0, 1.05))
    if len(_dying):
        _left.legend(fontsize=8)
        _dying.groupby(["scenario", "cause"]).size().unstack(fill_value=0).plot.barh(
            stacked=True, ax=_right
        )
    _right.set(title="deaths by cause, all seeds", ylabel="")
    _fig.tight_layout()
    _fig
    return


if __name__ == "__main__":
    app.run()
