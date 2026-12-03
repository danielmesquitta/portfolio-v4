//! Education: degrees and courses, on the white ground.

use leptos::prelude::*;

use crate::components::site::cards::EducationRow;
use crate::components::site::layout::{Ground, Section};
use crate::components::site::reveal::reveal;
use crate::i18n::{Locale, t, t_string, td_string, use_i18n};
use crate::logic::data::{COURSES, Course, Tag};
use crate::logic::locale::{MonthStyle, month_year};

/// The name of a course tag in the reader's language.
fn tag_name(locale: Locale, tag: Tag) -> String {
    match tag {
        Tag::Tech(name) => name.to_string(),
        Tag::RelationalDatabases => td_string!(locale, education.relational_databases).to_string(),
        Tag::Microservices => td_string!(locale, education.microservices).to_string(),
    }
}

/// One course row.
#[component]
fn CourseRow(course: Course) -> impl IntoView {
    let i18n = use_i18n();
    let date = Signal::derive(move || {
        month_year(
            i18n.get_locale(),
            course.year,
            course.month,
            MonthStyle::Short,
        )
    });
    let tags = Signal::derive(move || {
        let locale = i18n.get_locale();
        course
            .tags
            .iter()
            .map(|tag| tag_name(locale, *tag))
            .collect()
    });

    view! {
        <EducationRow
            date=date
            school=course.school
            logo=course.logo
            title=course.title.to_string()
            certificate=course.certificate
            tags=tags
        />
    }
}

#[component]
pub(crate) fn Education() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <Section id="education" ground=Ground::Paper labelledby="education-heading">
            <h2 use:reveal id="education-heading" class="rise type-display">
                {t!(i18n, education.heading)}
            </h2>
            <div class="flex flex-col gap-6 lg:gap-8">
                <h3 use:reveal class="rise type-heading">{t!(i18n, education.degrees)}</h3>
                <ul>
                    <EducationRow
                        date="2026–2027"
                        school="USP"
                        logo="/images/logo-usp.webp"
                        title=move || t_string!(i18n, education.usp_title)
                        subtitle=move || t_string!(i18n, education.usp_subtitle)
                    />
                    <EducationRow
                        date="2023–2025"
                        school="Estácio"
                        logo="/images/logo-estacio.webp"
                        title=move || t_string!(i18n, education.estacio_title)
                        subtitle=move || t_string!(i18n, education.estacio_subtitle)
                    />
                    <EducationRow
                        date="2021–2022"
                        school="UFU"
                        logo="/images/logo-ufu.webp"
                        title=move || t_string!(i18n, education.ufu_title)
                        subtitle=move || t_string!(i18n, education.ufu_subtitle)
                    />
                </ul>
            </div>
            <div class="flex flex-col gap-6 lg:gap-8">
                <h3 use:reveal class="rise type-heading">{t!(i18n, education.courses)}</h3>
                <ul>
                    {COURSES.iter().map(|course| view! { <CourseRow course=*course /> }).collect_view()}
                </ul>
            </div>
        </Section>
    }
}
