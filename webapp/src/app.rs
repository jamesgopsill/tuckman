use leptos::prelude::*;
use leptos_bootstrap::v5::{
    Button, ButtonKind, Card, CardBody, CardHeader, ContainerFluid, NavBar, NavBarBrand, Table,
};
use tuckman::TuckmanQuestionnaire;

#[component]
pub fn App() -> impl IntoView {
    let tuckman = RwSignal::new(TuckmanQuestionnaire::default());
    let mut indices: Vec<usize> = Vec::new();
    for i in 1..=32 {
        indices.push(i);
    }
    let forming = RwSignal::new(0);
    let storming = RwSignal::new(0);
    let norming = RwSignal::new(0);
    let performing = RwSignal::new(0);

    let submit = move |_| {
        let v = tuckman.get_untracked().forming_score();
        forming.set(v);
        let v = tuckman.get_untracked().storming_score();
        storming.set(v);
        let v = tuckman.get_untracked().norming_score();
        norming.set(v);
        let v = tuckman.get_untracked().performing_score();
        performing.set(v);
    };
    view! {
        <NavBar class="navbar-expand-lg bg-body-tertiary">
            <ContainerFluid>
                <NavBarBrand href="#">{"Tuckman Test"}</NavBarBrand>
            </ContainerFluid>
        </NavBar>

        <ContainerFluid>
            <Card class="mt-3">
                <CardHeader>Questions</CardHeader>
                <CardBody>
                    <Table>
                        <thead>
                            <tr>
                                <th>Question</th>
                                <th>Score</th>
                            </tr>
                        </thead>
                        <tbody>
                            {indices.into_iter().map(|q| view! {
                                 <Question qus=q questionnaire=tuckman />
                             }).collect::<Vec<_>>()}
                        </tbody>
                    </Table>
                </CardBody>
            </Card>

            <Card class="mt-3">
                <CardHeader>{"Results"}</CardHeader>
                <CardBody>
                    <Button on:click=submit kind=ButtonKind::Primary>Calculate Score</Button>
                    <Table>
                        <thead>
                            <tr>
                                <th>Forming</th>
                                <th>Storming</th>
                                <th>Norming</th>
                                <th>Performing</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr>
                                <td>{forming}</td>
                                <td>{storming}</td>
                                <td>{norming}</td>
                                <td>{performing}</td>
                            </tr>
                        </tbody>
                    </Table>
                </CardBody>
            </Card>

            <footer class="mb-5 ps-5 pe-5">
                <hr />
                <p class="text-center text-muted">{"- Tuckman Test -"}</p>
                <p class="text-center text-muted">{"Built in Rust using Leptos and Leptos-Bootstrap."}</p>
            </footer>
        </ContainerFluid>
    }
}

#[component]
pub fn Question(qus: usize, questionnaire: RwSignal<TuckmanQuestionnaire>) -> impl IntoView {
    view! {
        <tr>
            <td>{TuckmanQuestionnaire::question(qus)}</td>
            <td>
                <input
                    type="number"
                    class="form-control"
                    min=1
                    max=5
                    value=1
                    on:change:target=move |ev| {
                        let mut q = questionnaire.get_untracked();
                        if let Ok(val) = ev.target().value().parse() {
                            q.set_value(qus, val);
                        } else {
                            q.set_value(qus, 0);
                            ev.target().set_value("0");
                        }
                        questionnaire.set(q);
                    }
                />
            </td>
        </tr>
    }
}
