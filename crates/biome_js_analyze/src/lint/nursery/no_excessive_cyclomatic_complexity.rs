use biome_analyze::{
    AddVisitor, Phases, QueryMatch, Queryable, Rule, RuleDiagnostic, RuleSource, ServiceBag,
    Visitor, VisitorContext, context::RuleContext, declare_lint_rule,
};
use biome_console::markup;
use biome_diagnostics::Severity;
use biome_js_syntax::{
    AnyJsOptionalChainExpression, JsArrowFunctionExpression, JsAssignmentExpression,
    JsAssignmentOperator, JsConstructorClassMember, JsFunctionDeclaration,
    JsFunctionExportDefaultDeclaration, JsFunctionExpression, JsGetterClassMember,
    JsGetterObjectMember, JsInitializerClause, JsLanguage, JsMethodClassMember,
    JsMethodObjectMember, JsSetterClassMember, JsSetterObjectMember,
    JsStaticInitializationBlockClassMember, JsSyntaxKind, JsSyntaxNode, T,
    TsConstructorSignatureClassMember, TsDeclareFunctionDeclaration,
    TsDeclareFunctionExportDefaultDeclaration, TsGetterSignatureClassMember,
    TsMethodSignatureClassMember, TsSetterSignatureClassMember,
};
use biome_rowan::{AstNode, Language, SyntaxKindSet, SyntaxNode, TextRange, WalkEvent};
use biome_rule_options::no_excessive_cyclomatic_complexity::{
    CyclomaticComplexityVariant, NoExcessiveCyclomaticComplexityOptions,
};

declare_lint_rule! {
    /// Disallow scopes that exceed a given cyclomatic complexity.
    ///
    /// Cyclomatic complexity counts the linearly independent paths through a
    /// piece of code. Every path is a case that has to be understood when
    /// reading the code and covered separately when testing it, so a high count
    /// is a reliable signal that a scope is doing too much.
    ///
    /// Each of the following is scored on its own, starting at a complexity
    /// of `1`:
    ///
    /// - a function declaration, function expression, or arrow function;
    /// - a method, getter, setter, or constructor;
    /// - a class field initializer, including an `accessor` field;
    /// - a class static block;
    /// - a TypeScript signature that declares a callable without a body, such
    ///   as a `declare function`, an overload, or an `abstract` member.
    ///
    /// A nested scope never contributes to the scope that contains it, so
    /// extracting a branch into a helper always lowers the score of the
    /// original scope.
    ///
    /// The score grows by one for every `if`, `for`, `for...in`, `for...of`,
    /// `while`, `do...while`, `catch`, conditional expression, logical
    /// expression, logical assignment (`&&=`, `||=`, `??=`), optional member
    /// access, optional call, and default value, whether the default belongs to
    /// a parameter, a binding pattern, or a destructuring assignment. Nesting,
    /// `else`, `try`, `finally`, `default`, plain assignments, jumps, and calls
    /// are free.
    ///
    /// This rule reports a McCabe-style cyclomatic complexity count that matches
    /// ESLint's [`complexity`](https://eslint.org/docs/latest/rules/complexity)
    /// rule. It is unrelated to
    /// [`noExcessiveCognitiveComplexity`](https://biomejs.dev/linter/rules/no-excessive-cognitive-complexity),
    /// which scores how hard code is to read rather than how many paths it has,
    /// and the two rules can be enabled together.
    ///
    /// Please be aware of two differences from ESLint. The initializer of an
    /// `accessor` field is scored as its own scope, the same as any other class
    /// field initializer; ESLint charges it to the surrounding code instead,
    /// which attributes branches that run while an instance is constructed to a
    /// function that may never run them. A body-less TypeScript signature opens
    /// a scope of its own, where ESLint opens none because it has no body to
    /// walk. Such a signature holds no branches apart from any default values
    /// its parameters carry, so the difference is usually only visible at a
    /// `maxAllowedComplexity` of `0`.
    ///
    /// ## Examples
    ///
    /// ### Invalid
    ///
    /// ```json,options
    /// {
    ///     "options": {
    ///         "maxAllowedComplexity": 2
    ///     }
    /// }
    /// ```
    ///
    /// ```js,expect_diagnostic,use_options
    /// function size(value) {
    ///     if (value > 10) {
    ///         return "large";
    ///     } else if (value > 5) {
    ///         return "medium";
    ///     }
    ///     return "small";
    /// }
    /// ```
    ///
    /// ```js,expect_diagnostic,use_options
    /// const hasEvery = (a, b, c) => a && b && c;
    /// ```
    ///
    /// ### Valid
    ///
    /// Extracting a branch into its own function lowers the complexity of both
    /// scopes below the maximum:
    ///
    /// ```js,use_options
    /// function size(value) {
    ///     return value > 5 ? describeLarge(value) : "small";
    /// }
    ///
    /// function describeLarge(value) {
    ///     return value > 10 ? "large" : "medium";
    /// }
    /// ```
    ///
    /// ## Options
    ///
    /// ### `maxAllowedComplexity`
    ///
    /// The highest cyclomatic complexity a scope may have. A scope is reported
    /// only when its complexity is strictly greater than this value.
    ///
    /// Default: `20`
    ///
    /// ```json,options
    /// {
    ///     "options": {
    ///         "maxAllowedComplexity": 3
    ///     }
    /// }
    /// ```
    ///
    /// With a maximum of `3`, a scope with four paths is reported:
    ///
    /// ```js,expect_diagnostic,use_options
    /// function paths(a, b, c, d) {
    ///     return a || b || c || d;
    /// }
    /// ```
    ///
    /// ### `variant`
    ///
    /// Selects how a `switch` statement is scored.
    ///
    /// - `"classic"`: every `case` clause other than `default` adds one, the
    ///   same model ESLint uses. Several labels that fall through to one
    ///   statement still add one each, rather than counting as a single branch.
    /// - `"modified"`: the whole `switch` adds one, no matter how many `case`
    ///   clauses it has. This is ESLint's `"modified"` variant: it counts fewer
    ///   branches for a large `switch` than McCabe-style scoring does.
    ///
    /// Default: `"classic"`
    ///
    /// ```json,options
    /// {
    ///     "options": {
    ///         "maxAllowedComplexity": 2,
    ///         "variant": "modified"
    ///     }
    /// }
    /// ```
    ///
    /// A `switch` with three cases scores `2` under `"modified"`, so this
    /// function is allowed even though `"classic"` would score it `4`:
    ///
    /// ```js,use_options
    /// function pick(value) {
    ///     switch (value) {
    ///         case 1: return "one";
    ///         case 2: return "two";
    ///         case 3: return "three";
    ///         default: return "other";
    ///     }
    /// }
    /// ```
    ///
    pub NoExcessiveCyclomaticComplexity {
        version: "next",
        name: "noExcessiveCyclomaticComplexity",
        language: "js",
        sources: &[RuleSource::Eslint("complexity").same()],
        recommended: false,
        severity: Severity::Information,
    }
}

impl Rule for NoExcessiveCyclomaticComplexity {
    type Query = CyclomaticComplexityScope;
    type State = u32;
    type Signals = Option<Self::State>;
    type Options = NoExcessiveCyclomaticComplexityOptions;

    fn run(ctx: &RuleContext<Self>) -> Self::Signals {
        let options = ctx.options();
        let complexity = complexity_of(&ctx.query().node, options.variant());
        (complexity > options.max_allowed_complexity()).then_some(complexity)
    }

    fn diagnostic(ctx: &RuleContext<Self>, complexity: &Self::State) -> Option<RuleDiagnostic> {
        let scope = &ctx.query().node;
        let max_allowed_complexity = ctx.options().max_allowed_complexity();
        let subject = subject_of(scope);

        Some(
            RuleDiagnostic::new(
                rule_category!(),
                label_range(scope),
                markup! {
                    "Excessive cyclomatic complexity of "{complexity}" detected (max: "{max_allowed_complexity}")."
                },
            )
            .note(markup! {
                "Each independent path through this "{subject}
                " has to be understood and tested separately."
            })
            .note(markup! {
                "Reduce the number of branches in this "{subject}
                ", for example by extracting some of them into their own functions."
            }),
        )
    }
}

/// A piece of code whose cyclomatic complexity is scored on its own.
#[derive(Clone)]
pub struct CyclomaticComplexityScope {
    /// The node that opens the scope.
    ///
    /// A method-like member is represented by the member itself even though its
    /// name is scored with the surrounding code; see [`belongs_to_another_scope`].
    node: JsSyntaxNode,
}

impl QueryMatch for CyclomaticComplexityScope {
    fn text_range(&self) -> TextRange {
        self.node.text_range()
    }
}

impl Queryable for CyclomaticComplexityScope {
    type Input = Self;
    type Language = JsLanguage;
    type Output = Self;
    type Services = ();

    fn build_visitor(
        analyzer: &mut impl AddVisitor<Self::Language>,
        _: &<Self::Language as Language>::Root,
    ) {
        analyzer.add_visitor(Phases::Syntax, || CyclomaticComplexityScopeVisitor);
    }

    fn unwrap_match(_: &ServiceBag, query: &Self::Input) -> Self::Output {
        query.clone()
    }
}

/// The kinds of the functions whose whole subtree is a single scope.
const FUNCTION_KINDS: SyntaxKindSet<JsLanguage> = JsArrowFunctionExpression::KIND_SET
    .union(JsFunctionDeclaration::KIND_SET)
    .union(JsFunctionExportDefaultDeclaration::KIND_SET)
    .union(JsFunctionExpression::KIND_SET)
    .union(TsDeclareFunctionDeclaration::KIND_SET)
    .union(TsDeclareFunctionExportDefaultDeclaration::KIND_SET);

/// The kinds of the class and object members that hold a parameter list and,
/// unless they are a TypeScript-only signature, a body.
const METHOD_LIKE_KINDS: SyntaxKindSet<JsLanguage> = JsConstructorClassMember::KIND_SET
    .union(JsGetterClassMember::KIND_SET)
    .union(JsGetterObjectMember::KIND_SET)
    .union(JsMethodClassMember::KIND_SET)
    .union(JsMethodObjectMember::KIND_SET)
    .union(JsSetterClassMember::KIND_SET)
    .union(JsSetterObjectMember::KIND_SET)
    .union(TsConstructorSignatureClassMember::KIND_SET)
    .union(TsGetterSignatureClassMember::KIND_SET)
    .union(TsMethodSignatureClassMember::KIND_SET)
    .union(TsSetterSignatureClassMember::KIND_SET);

struct CyclomaticComplexityScopeVisitor;

impl Visitor for CyclomaticComplexityScopeVisitor {
    type Language = JsLanguage;

    fn visited_kinds(
        &self,
        _: Option<SyntaxKindSet<JsLanguage>>,
    ) -> Option<SyntaxKindSet<JsLanguage>> {
        Some(
            FUNCTION_KINDS
                .union(METHOD_LIKE_KINDS)
                .union(JsStaticInitializationBlockClassMember::KIND_SET)
                .union(JsInitializerClause::KIND_SET),
        )
    }

    fn visit(
        &mut self,
        event: &WalkEvent<SyntaxNode<Self::Language>>,
        mut ctx: VisitorContext<Self::Language>,
    ) {
        if let WalkEvent::Enter(node) = event
            && is_scope(node)
        {
            ctx.match_query(CyclomaticComplexityScope { node: node.clone() });
        }
    }
}

/// Returns whether `node` opens a scope that is scored on its own.
///
/// Every kind accepted here must also be in the set that
/// `CyclomaticComplexityScopeVisitor::visited_kinds` returns, or the analyzer
/// may skip it and the scope is never reported.
fn is_scope(node: &JsSyntaxNode) -> bool {
    is_function(node.kind())
        || is_method_like(node.kind())
        || node.kind() == JsSyntaxKind::JS_STATIC_INITIALIZATION_BLOCK_CLASS_MEMBER
        || is_class_field_value(node)
}

/// Returns whether `kind` is a function whose whole subtree is a single scope.
fn is_function(kind: JsSyntaxKind) -> bool {
    FUNCTION_KINDS.matches(kind)
}

/// Returns whether `kind` is a class or object member that holds a parameter
/// list and, unless it is a TypeScript-only signature, a body.
fn is_method_like(kind: JsSyntaxKind) -> bool {
    METHOD_LIKE_KINDS.matches(kind)
}

/// Returns whether `kind` names a method-like member rather than describing what
/// the member evaluates.
///
/// The modifier lists are included because a method, getter, or setter keeps its
/// decorators there, and a decorator is scored with the code around the class.
/// A constructor cannot carry a decorator, but its modifier list is listed too
/// so that the partition below stays exhaustive.
///
/// This must name every `modifiers` and `name` slot of every kind in
/// [`is_method_like`], because [`belongs_to_another_scope`] treats the children
/// it does not name as belonging to the member.
fn is_member_name(kind: JsSyntaxKind) -> bool {
    use JsSyntaxKind::*;
    matches!(
        kind,
        JS_COMPUTED_MEMBER_NAME
            | JS_CONSTRUCTOR_MODIFIER_LIST
            | JS_LITERAL_MEMBER_NAME
            // A metavariable only appears when Grit metavariables are enabled,
            // which the linter never does. It is named so that the partition
            // stays exhaustive if that changes.
            | JS_METAVARIABLE
            | JS_METHOD_MODIFIER_LIST
            | JS_PRIVATE_CLASS_MEMBER_NAME
            | TS_METHOD_SIGNATURE_MODIFIER_LIST
    )
}

/// Returns whether `node` is the initializer of a class field.
fn is_class_field_value(node: &JsSyntaxNode) -> bool {
    use JsSyntaxKind::*;
    node.kind() == JS_INITIALIZER_CLAUSE
        && node.parent().is_some_and(|parent| {
            matches!(
                parent.kind(),
                JS_PROPERTY_CLASS_MEMBER | TS_INITIALIZED_PROPERTY_SIGNATURE_CLASS_MEMBER
            )
        })
}

/// Returns whether `node` is a default value, which adds the path taken when the
/// value it stands in for is missing.
///
/// Defaults in a binding pattern (`function f(a = 1) {}`) and in an assignment
/// target (`({ a = 1 } = b)`) both count. Each evaluates only when its subject
/// is `undefined`, so each is a condition in the control flow, which is what
/// the cyclomatic measure counts.
///
/// The initializer of a variable declarator, an enum member, or a class field
/// always evaluates, so none of those is a default.
fn is_default_value(node: &JsSyntaxNode) -> bool {
    use JsSyntaxKind::*;
    node.parent().is_some_and(|parent| {
        matches!(
            parent.kind(),
            JS_ARRAY_ASSIGNMENT_PATTERN_ELEMENT
                | JS_ARRAY_BINDING_PATTERN_ELEMENT
                | JS_FORMAL_PARAMETER
                | JS_OBJECT_ASSIGNMENT_PATTERN_PROPERTY
                | JS_OBJECT_ASSIGNMENT_PATTERN_SHORTHAND_PROPERTY
                | JS_OBJECT_BINDING_PATTERN_PROPERTY
                | JS_OBJECT_BINDING_PATTERN_SHORTHAND_PROPERTY
        )
    })
}

/// Returns the cyclomatic complexity of the scope opened by `scope`.
fn complexity_of(scope: &JsSyntaxNode, variant: CyclomaticComplexityVariant) -> u32 {
    // Every scope has one path through it before any branch is taken.
    let mut complexity = 1u32;
    let mut preorder = scope.preorder();
    // The scope's own node stands for that first path and is never scored again.
    preorder.next();

    while let Some(event) = preorder.next() {
        let WalkEvent::Enter(node) = event else {
            continue;
        };
        if belongs_to_another_scope(&node, scope) {
            preorder.skip_subtree();
            continue;
        }
        complexity = complexity.saturating_add(paths_added_by(&node, variant));
    }

    complexity
}

/// Returns whether `node` is scored with a scope other than the one opened by
/// `scope`, so that walking `scope` has to stop there.
///
/// A method-like member is the boundary between two scopes: its parameters and
/// body belong to the member, while its name and decorators belong to the code
/// surrounding the class or object literal. A computed key is therefore scored
/// with the scope that contains the class, not with the member it names.
fn belongs_to_another_scope(node: &JsSyntaxNode, scope: &JsSyntaxNode) -> bool {
    if is_function(node.kind())
        || node.kind() == JsSyntaxKind::JS_STATIC_INITIALIZATION_BLOCK_CLASS_MEMBER
        || is_class_field_value(node)
    {
        return true;
    }

    node.parent().is_some_and(|parent| {
        is_method_like(parent.kind()) && is_member_name(node.kind()) == (parent == *scope)
    })
}

/// Returns how many independent paths `node` adds to the scope it is scored
/// with.
fn paths_added_by(node: &JsSyntaxNode, variant: CyclomaticComplexityVariant) -> u32 {
    use JsSyntaxKind::*;
    match node.kind() {
        JS_CATCH_CLAUSE
        | JS_CONDITIONAL_EXPRESSION
        | JS_DO_WHILE_STATEMENT
        | JS_FOR_IN_STATEMENT
        | JS_FOR_OF_STATEMENT
        | JS_FOR_STATEMENT
        | JS_IF_STATEMENT
        | JS_LOGICAL_EXPRESSION
        | JS_WHILE_STATEMENT => 1,
        JS_CASE_CLAUSE => u32::from(variant == CyclomaticComplexityVariant::Classic),
        JS_SWITCH_STATEMENT => u32::from(variant == CyclomaticComplexityVariant::Modified),
        JS_INITIALIZER_CLAUSE => u32::from(is_default_value(node)),
        JS_ASSIGNMENT_EXPRESSION => u32::from(
            JsAssignmentExpression::cast_ref(node)
                .and_then(|assignment| assignment.operator().ok())
                .is_some_and(|operator| {
                    matches!(
                        operator,
                        JsAssignmentOperator::LogicalAndAssign
                            | JsAssignmentOperator::LogicalOrAssign
                            | JsAssignmentOperator::NullishCoalescingAssign
                    )
                }),
        ),
        JS_CALL_EXPRESSION | JS_COMPUTED_MEMBER_EXPRESSION | JS_STATIC_MEMBER_EXPRESSION => {
            u32::from(
                AnyJsOptionalChainExpression::cast_ref(node)
                    .is_some_and(|expression| expression.is_optional()),
            )
        }
        _ => 0,
    }
}

/// Returns the range that identifies `scope` in a diagnostic.
///
/// The name of the scope is preferred so that the code frame stays short, then
/// the token that introduces it. A scope spans at least one token, so its own
/// range always serves as a last resort.
///
/// This is deliberately infallible. A scope is reported only after its
/// complexity has already been found to exceed the maximum, so a missing range
/// must not be able to discard that result.
fn label_range(scope: &JsSyntaxNode) -> TextRange {
    [scope_name_range(scope), introducing_token_range(scope)]
        .into_iter()
        .flatten()
        .find(|range| !range.is_empty())
        .unwrap_or_else(|| scope.text_trimmed_range())
}

/// Returns the range of the name a scope is declared with, if it has one.
///
/// A class field initializer is anonymous, so the field it initializes is what
/// tells the user which one was reported.
fn scope_name_range(scope: &JsSyntaxNode) -> Option<TextRange> {
    use JsSyntaxKind::*;
    let declaration = match scope.kind() {
        // An arrow function is always anonymous, and a single parameter written
        // without parentheses would otherwise be mistaken for its name.
        JS_ARROW_FUNCTION_EXPRESSION => return None,
        JS_INITIALIZER_CLAUSE => scope.parent()?,
        _ => scope.clone(),
    };

    declaration
        .children()
        .find(|child| {
            matches!(
                child.kind(),
                JS_COMPUTED_MEMBER_NAME
                    | JS_IDENTIFIER_BINDING
                    | JS_LITERAL_MEMBER_NAME
                    | JS_PRIVATE_CLASS_MEMBER_NAME
            )
        })
        .map(|name| name.text_trimmed_range())
}

/// Returns the range of the token that introduces an anonymous scope.
fn introducing_token_range(scope: &JsSyntaxNode) -> Option<TextRange> {
    scope
        .children_with_tokens()
        .filter_map(|element| element.into_token())
        .find(|token| matches!(token.kind(), T![function] | T![=>] | T![static]))
        .map(|token| token.text_trimmed_range())
}

/// Returns how a scope is referred to in a diagnostic.
fn subject_of(scope: &JsSyntaxNode) -> &'static str {
    use JsSyntaxKind::*;
    match scope.kind() {
        JS_INITIALIZER_CLAUSE => "class field initializer",
        JS_STATIC_INITIALIZATION_BLOCK_CLASS_MEMBER => "class static block",
        JS_CONSTRUCTOR_CLASS_MEMBER | TS_CONSTRUCTOR_SIGNATURE_CLASS_MEMBER => "constructor",
        JS_GETTER_CLASS_MEMBER | JS_GETTER_OBJECT_MEMBER | TS_GETTER_SIGNATURE_CLASS_MEMBER => {
            "getter"
        }
        JS_SETTER_CLASS_MEMBER | JS_SETTER_OBJECT_MEMBER | TS_SETTER_SIGNATURE_CLASS_MEMBER => {
            "setter"
        }
        JS_METHOD_CLASS_MEMBER | JS_METHOD_OBJECT_MEMBER | TS_METHOD_SIGNATURE_CLASS_MEMBER => {
            "method"
        }
        _ => "function",
    }
}
