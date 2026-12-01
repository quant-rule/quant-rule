import { describe, expect, test } from "bun:test";
import { CRITERIA_OPERATORS, criteriaObject, emptyCriterion } from "./criteria";

describe("the structured criteria", () => {
  test("offers the five documented operators", () => {
    expect(CRITERIA_OPERATORS).toEqual(["gte", "lte", "gt", "lt", "eq"]);
  });

  test("starts a row empty with a gte operator", () => {
    expect(emptyCriterion()).toEqual({
      metric: "",
      operator: "gte",
      target: "",
      unit: "",
    });
  });

  test("turns complete rows into the structured object", () => {
    expect(
      criteriaObject([
        { metric: "profit_factor", operator: "gte", target: "1.2", unit: "ratio" },
      ]),
    ).toEqual({
      criteria: [
        { metric: "profit_factor", operator: "gte", target: 1.2, unit: "ratio" },
      ],
    });
  });

  test("refuses an empty or partially filled row", () => {
    expect(criteriaObject([])).toBeNull();
    expect(
      criteriaObject([{ metric: "profit_factor", operator: "gte", target: "", unit: "" }]),
    ).toBeNull();
    expect(
      criteriaObject([{ metric: "", operator: "gte", target: "1.2", unit: "" }]),
    ).toBeNull();
  });
});
