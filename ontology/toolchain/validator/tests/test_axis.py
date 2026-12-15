"""
tests/test_axis.py — the AXIS registry is read from M3 (Michel, 2026-12-15).

Author : Echopraxium with the collaboration of Claude AI
"""
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

from checks import axis  # noqa: E402

M3 = HERE.parents[2] / "M3_GenesisGrammar.jsonld"


def _m0(*values):
    node = {"@id": "m0.demo:Part", "@type": "m0:ScaleModelPart"}
    if values:
        node["m3:hasFacetValue"] = [{"@id": v} for v in values]
    return json.dumps({"@graph": [node]})


def _codes(findings):
    return sorted(f["id"] for f in findings)


def test_registry_is_read_from_m3():
    axis.load_registry(M3.read_text(encoding="utf-8"))
    for v in ("audience.KitUser", "scaleModelRole.Sensor",
              "scaleModelRole.Regulator", "scaleModelRole.Actuator"):
        assert v in axis._FACET_VALUES


def test_registered_values_pass_multi_valued():
    axis.load_registry(M3.read_text(encoding="utf-8"))
    text = _m0("m3:scaleModelRole.Sensor", "m3:scaleModelRole.Regulator")
    assert _codes(axis.run("instances/poclets/Demo/M0_Demo.jsonld", text)) == []


def test_unregistered_value_is_axis_2():
    axis.load_registry(M3.read_text(encoding="utf-8"))
    text = _m0("m3:scaleModelRole.Gauge")
    assert _codes(axis.run("instances/poclets/Demo/M0_Demo.jsonld", text)) == ["AXIS-2"]


def test_unloaded_registry_is_axis_0_not_a_pass():
    axis.load_registry(None)
    text = _m0("m3:scaleModelRole.Sensor")
    assert _codes(axis.run("instances/poclets/Demo/M0_Demo.jsonld", text)) == ["AXIS-0"]
    axis.load_registry(M3.read_text(encoding="utf-8"))
